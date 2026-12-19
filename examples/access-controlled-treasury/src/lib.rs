#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token::TokenClient,
    Address, Env,
};

#[contracttype]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Admin = 1,
    Operator = 2,
    Auditor = 3,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditSummary {
    pub balance: i128,
    pub total_deposited: i128,
    pub total_withdrawn: i128,
    pub paused: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    Admin,
    Role(Address),
    TotalDeposited,
    TotalWithdrawn,
    Paused,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TreasuryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidAmount = 4,
    InsufficientBalance = 5,
    Paused = 6,
}

#[contract]
#[derive(Default)]
pub struct AccessControlledTreasury;

#[contractimpl]
impl AccessControlledTreasury {
    /// Initializes the treasury with an admin and a single settlement token.
    pub fn initialize(env: Env, admin: Address, token: Address) -> Result<(), TreasuryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(TreasuryError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage()
            .instance()
            .set(&DataKey::Role(admin.clone()), &Role::Admin);
        env.storage().instance().set(&DataKey::TotalDeposited, &0_i128);
        env.storage().instance().set(&DataKey::TotalWithdrawn, &0_i128);
        env.storage().instance().set(&DataKey::Paused, &false);
        Ok(())
    }

    /// Grants a role (`Admin`, `Operator`, or `Auditor`) to `account`. Admin-only.
    pub fn grant_role(
        env: Env,
        caller: Address,
        account: Address,
        role: Role,
    ) -> Result<(), TreasuryError> {
        Self::require_role(&env, &caller, Role::Admin)?;
        env.storage().instance().set(&DataKey::Role(account), &role);
        Ok(())
    }

    /// Revokes any role held by `account`. Admin-only.
    pub fn revoke_role(env: Env, caller: Address, account: Address) -> Result<(), TreasuryError> {
        Self::require_role(&env, &caller, Role::Admin)?;
        env.storage().instance().remove(&DataKey::Role(account));
        Ok(())
    }

    /// Returns the role assigned to `account`, if any.
    pub fn role_of(env: Env, account: Address) -> Option<Role> {
        env.storage().instance().get(&DataKey::Role(account))
    }

    /// Pauses or unpauses treasury withdrawals. Admin-only.
    pub fn set_paused(env: Env, caller: Address, paused: bool) -> Result<(), TreasuryError> {
        Self::require_role(&env, &caller, Role::Admin)?;
        env.storage().instance().set(&DataKey::Paused, &paused);
        Ok(())
    }

    /// Deposits `amount` of the configured token into the treasury.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), TreasuryError> {
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }
        from.require_auth();
        let token = Self::token(&env)?;
        let client = TokenClient::new(&env, &token);
        client.transfer(&from, &env.current_contract_address(), &amount);

        let total: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalDeposited)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalDeposited, &(total + amount));

        env.events()
            .publish((symbol_short!("deposit"), from), amount);
        Ok(())
    }

    /// Withdraws `amount` to `recipient`. Callable by `Admin` or `Operator` when unpaused.
    pub fn withdraw(
        env: Env,
        caller: Address,
        recipient: Address,
        amount: i128,
    ) -> Result<(), TreasuryError> {
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }
        let paused: bool = env
            .storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false);
        if paused {
            return Err(TreasuryError::Paused);
        }

        let role = Self::get_role_authed(&env, &caller)?;
        if role != Role::Admin && role != Role::Operator {
            return Err(TreasuryError::Unauthorized);
        }

        let token = Self::token(&env)?;
        let client = TokenClient::new(&env, &token);
        let balance = client.balance(&env.current_contract_address());
        if balance < amount {
            return Err(TreasuryError::InsufficientBalance);
        }
        client.transfer(&env.current_contract_address(), &recipient, &amount);

        let total: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalWithdrawn)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalWithdrawn, &(total + amount));

        env.events()
            .publish((symbol_short!("withdraw"), recipient), amount);
        Ok(())
    }

    /// Returns a read-only audit summary. Callable by `Admin` or `Auditor`.
    pub fn audit_summary(env: Env, caller: Address) -> Result<AuditSummary, TreasuryError> {
        let role = Self::get_role_authed(&env, &caller)?;
        if role != Role::Admin && role != Role::Auditor {
            return Err(TreasuryError::Unauthorized);
        }

        let token = Self::token(&env)?;
        let client = TokenClient::new(&env, &token);
        let balance = client.balance(&env.current_contract_address());
        let total_deposited = env
            .storage()
            .instance()
            .get(&DataKey::TotalDeposited)
            .unwrap_or(0);
        let total_withdrawn = env
            .storage()
            .instance()
            .get(&DataKey::TotalWithdrawn)
            .unwrap_or(0);
        let paused = env
            .storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false);

        Ok(AuditSummary {
            balance,
            total_deposited,
            total_withdrawn,
            paused,
        })
    }

    fn token(env: &Env) -> Result<Address, TreasuryError> {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(TreasuryError::NotInitialized)
    }

    fn get_role_authed(env: &Env, caller: &Address) -> Result<Role, TreasuryError> {
        if !env.storage().instance().has(&DataKey::Admin) {
            return Err(TreasuryError::NotInitialized);
        }
        caller.require_auth();
        env.storage()
            .instance()
            .get(&DataKey::Role(caller.clone()))
            .ok_or(TreasuryError::Unauthorized)
    }

    fn require_role(env: &Env, caller: &Address, required: Role) -> Result<(), TreasuryError> {
        let role = Self::get_role_authed(env, caller)?;
        if role != required {
            return Err(TreasuryError::Unauthorized);
        }
        Ok(())
    }
}
