#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, BytesN, Env,
};

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V1State {
    pub counter: u64,
    pub owner: Address,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct V2State {
    pub counter: u64,
    pub owner: Address,
    pub migration_note_code: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    SchemaVersion,
    LegacyState,
    V2State,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum UpgradeError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidVersion = 4,
}

#[contract]
#[derive(Default)]
pub struct UpgradeableContract;

#[contractimpl]
impl UpgradeableContract {
    /// Initializes the contract at schema version 1.
    pub fn initialize(env: Env, admin: Address) -> Result<(), UpgradeError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(UpgradeError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::SchemaVersion, &1_u32);
        env.storage().instance().set(
            &DataKey::LegacyState,
            &V1State {
                counter: 0,
                owner: admin,
            },
        );
        Ok(())
    }

    /// Increments the active counter (works across both V1 and V2 storage layouts).
    pub fn increment(env: Env, delta: u64) -> Result<u64, UpgradeError> {
        let version = Self::schema_version(env.clone());
        if version == 0 {
            return Err(UpgradeError::NotInitialized);
        }
        if version == 1 {
            let mut st: V1State = env
                .storage()
                .instance()
                .get(&DataKey::LegacyState)
                .ok_or(UpgradeError::NotInitialized)?;
            st.counter += delta;
            env.storage().instance().set(&DataKey::LegacyState, &st);
            Ok(st.counter)
        } else {
            let mut st: V2State = env
                .storage()
                .instance()
                .get(&DataKey::V2State)
                .ok_or(UpgradeError::NotInitialized)?;
            st.counter += delta;
            env.storage().instance().set(&DataKey::V2State, &st);
            Ok(st.counter)
        }
    }

    /// Upgrades the contract WASM using Soroban's native `update_current_contract_wasm`.
    pub fn upgrade(env: Env, caller: Address, new_wasm_hash: BytesN<32>) -> Result<(), UpgradeError> {
        Self::require_admin(&env, &caller)?;
        env.deployer()
            .update_current_contract_wasm(new_wasm_hash.clone());
        env.events()
            .publish((symbol_short!("upgrade"),), new_wasm_hash);
        Ok(())
    }

    /// Migrates V1 storage into V2 storage, preserving the counter and owner.
    pub fn migrate_v1_to_v2(
        env: Env,
        caller: Address,
        migration_note_code: u32,
    ) -> Result<V2State, UpgradeError> {
        Self::require_admin(&env, &caller)?;
        let version = Self::schema_version(env.clone());
        if version != 1 {
            return Err(UpgradeError::InvalidVersion);
        }
        let v1: V1State = env
            .storage()
            .instance()
            .get(&DataKey::LegacyState)
            .ok_or(UpgradeError::NotInitialized)?;

        let v2 = V2State {
            counter: v1.counter,
            owner: v1.owner,
            migration_note_code,
        };
        env.storage().instance().set(&DataKey::V2State, &v2);
        env.storage().instance().remove(&DataKey::LegacyState);
        env.storage().instance().set(&DataKey::SchemaVersion, &2_u32);
        env.events()
            .publish((symbol_short!("migrate"),), (1_u32, 2_u32));
        Ok(v2)
    }

    pub fn schema_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::SchemaVersion)
            .unwrap_or(0)
    }

    pub fn v2_state(env: Env) -> Option<V2State> {
        env.storage().instance().get(&DataKey::V2State)
    }

    fn require_admin(env: &Env, caller: &Address) -> Result<(), UpgradeError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(UpgradeError::NotInitialized)?;
        caller.require_auth();
        if *caller != admin {
            return Err(UpgradeError::Unauthorized);
        }
        Ok(())
    }
}
