#![no_std]
#![allow(deprecated)]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env};

/// A single deposit held in the vault.
#[contracttype]
#[derive(Clone)]
pub struct Deposit {
    /// Address that deposited the tokens.
    pub owner: Address,
    /// Token contract address.
    pub token: Address,
    /// Amount locked.
    pub amount: i128,
    /// Unix timestamp before which `withdraw` is rejected.
    pub unlock_time: u64,
    /// True once the deposit has been withdrawn.
    pub withdrawn: bool,
}

#[contracttype]
enum DataKey {
    /// Next deposit ID (monotonically increasing u64).
    NextId,
    /// Deposit(id)
    Deposit(u64),
    /// Reentrancy mutex lock flag held while an external transfer is in flight.
    ReentrancyLock,
}

/// A time-locked vault protected by a storage-backed reentrancy guard.
///
/// ## Reentrancy Guard Pattern
///
/// External token transfers (`token::Client::transfer`) can invoke receiver
/// hooks or custom token contracts that attempt to re-enter [`Vault::withdraw`]
/// before the state update completes. To prevent double-withdrawal attacks:
///
/// 1. Acquire the mutex via [`Vault::acquire_reentrancy_lock`] at entry.
/// 2. Apply state changes before external calls (Checks-Effects-Interactions).
/// 3. Release the mutex via [`Vault::release_reentrancy_lock`] once the external
///    interaction completes.
#[contract]
#[derive(Default)]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Lock `amount` tokens until `unlock_time`.
    ///
    /// Returns the deposit ID assigned to this deposit.
    pub fn deposit(env: Env, owner: Address, token: Address, amount: i128, unlock_time: u64) -> u64 {
        owner.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        if unlock_time <= env.ledger().timestamp() {
            panic!("unlock_time must be in the future");
        }

        token::Client::new(&env, &token).transfer(&owner, env.current_contract_address(), &amount);

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(0u64);
        env.storage()
            .instance()
            .set(&DataKey::NextId, &(id + 1));
        env.storage().instance().set(
            &DataKey::Deposit(id),
            &Deposit {
                owner: owner.clone(),
                token,
                amount,
                unlock_time,
                withdrawn: false,
            },
        );

        env.events().publish((symbol_short!("deposit"),), (id, owner, amount));
        id
    }

    /// Withdraw locked funds once `unlock_time` has passed.
    ///
    /// Only the original owner may call this. Protected by a reentrancy mutex
    /// lock so nested reentrant invocations revert immediately.
    pub fn withdraw(env: Env, id: u64) {
        Self::acquire_reentrancy_lock(&env);

        let mut dep: Deposit = env
            .storage()
            .instance()
            .get(&DataKey::Deposit(id))
            .unwrap_or_else(|| panic!("deposit not found"));

        if dep.withdrawn {
            panic!("already withdrawn");
        }
        if env.ledger().timestamp() < dep.unlock_time {
            panic!("funds are still locked");
        }

        dep.owner.require_auth();
        dep.withdrawn = true;
        env.storage().instance().set(&DataKey::Deposit(id), &dep);

        token::Client::new(&env, &dep.token).transfer(
            &env.current_contract_address(),
            &dep.owner,
            &dep.amount,
        );

        env.events()
            .publish((symbol_short!("withdraw"),), (id, dep.owner, dep.amount));

        Self::release_reentrancy_lock(&env);
    }

    /// Acquires the reentrancy mutex lock, panicking if already locked.
    pub fn acquire_reentrancy_lock(env: &Env) {
        let locked: bool = env
            .storage()
            .temporary()
            .get(&DataKey::ReentrancyLock)
            .unwrap_or(false);
        if locked {
            panic!("reentrancy guard: lock already acquired");
        }
        env.storage()
            .temporary()
            .set(&DataKey::ReentrancyLock, &true);
    }

    /// Releases the reentrancy mutex lock.
    pub fn release_reentrancy_lock(env: &Env) {
        env.storage()
            .temporary()
            .remove(&DataKey::ReentrancyLock);
    }

    /// Returns whether the reentrancy mutex lock is currently held.
    pub fn is_locked(env: Env) -> bool {
        env.storage()
            .temporary()
            .get(&DataKey::ReentrancyLock)
            .unwrap_or(false)
    }

    /// Return the deposit record for the given ID.
    pub fn get_deposit(env: Env, id: u64) -> Deposit {
        env.storage()
            .instance()
            .get(&DataKey::Deposit(id))
            .unwrap_or_else(|| panic!("deposit not found"))
    }
}

#[cfg(test)]
mod test;
