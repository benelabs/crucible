#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env};

/// Rent-extension constants (in ledgers, ~5s per ledger on Stellar).
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = 7 * DAY_IN_LEDGERS;
const PERSISTENT_BUMP_AMOUNT: u32 = 90 * DAY_IN_LEDGERS;
const PERSISTENT_LIFETIME_THRESHOLD: u32 = 14 * DAY_IN_LEDGERS;

/// Compact user state packing balance, flags, and last-updated timestamp into
/// one persistent storage entry instead of three separate keys, cutting ledger
/// entry rent overhead.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackedAccount {
    pub balance: i128,
    pub last_updated: u64,
    pub frozen: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Persistent packed user state (kept alive via TTL extension).
    Account(Address),
    /// Temporary ephemeral session nonce (auto-expires without long-term rent).
    TempNonce(Address),
}

/// Demonstrates Soroban storage rent optimization techniques:
/// 1. Packing related fields into a single struct to reduce ledger entry count.
/// 2. Using temporary storage for ephemeral nonces that do not need long-term rent.
/// 3. Extending instance and persistent TTLs on write/read to stay rent-exempt.
#[contract]
#[derive(Default)]
pub struct RentOptimizedStore;

#[contractimpl]
impl RentOptimizedStore {
    /// Updates a user's packed persistent record and extends both instance and
    /// persistent entry TTLs to prevent archival.
    pub fn upsert_account(env: Env, user: Address, delta: i128, frozen: bool) -> PackedAccount {
        user.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = DataKey::Account(user.clone());
        let mut record = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(PackedAccount {
                balance: 0,
                last_updated: 0,
                frozen: false,
            });

        record.balance += delta;
        record.last_updated = env.ledger().timestamp();
        record.frozen = frozen;

        env.storage().persistent().set(&key, &record);
        env.storage().persistent().extend_ttl(
            &key,
            PERSISTENT_LIFETIME_THRESHOLD,
            PERSISTENT_BUMP_AMOUNT,
        );

        env.events().publish((symbol_short!("upsert"),), user);
        record
    }

    /// Reads the packed persistent account and refreshes its TTL if needed.
    pub fn get_account(env: Env, user: Address) -> Option<PackedAccount> {
        let key = DataKey::Account(user);
        let record: Option<PackedAccount> = env.storage().persistent().get(&key);
        if record.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                PERSISTENT_LIFETIME_THRESHOLD,
                PERSISTENT_BUMP_AMOUNT,
            );
        }
        record
    }

    /// Records a short-lived nonce in temporary storage so it incurs minimal rent
    /// and expires automatically.
    pub fn set_temp_nonce(env: Env, user: Address, nonce: u64) {
        user.require_auth();
        let key = DataKey::TempNonce(user);
        env.storage().temporary().set(&key, &nonce);
        env.storage()
            .temporary()
            .extend_ttl(&key, DAY_IN_LEDGERS, DAY_IN_LEDGERS * 2);
    }

    /// Reads the ephemeral temporary nonce.
    pub fn get_temp_nonce(env: Env, user: Address) -> Option<u64> {
        env.storage().temporary().get(&DataKey::TempNonce(user))
    }
}
