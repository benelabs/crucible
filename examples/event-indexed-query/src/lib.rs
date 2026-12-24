#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

/// Structured payload emitted for indexed order lifecycle events.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderPayload {
    pub amount: i128,
    pub timestamp: u64,
}

/// Demonstrates structured, topic-indexed Soroban events designed for
/// deterministic backend event-indexer ingestion and Crucible topic queries.
#[contract]
#[derive(Default)]
pub struct EventIndexedRegistry;

#[contractimpl]
impl EventIndexedRegistry {
    /// Emits a `created` event indexed by `(Symbol("order"), Symbol("created"), owner, order_id)`.
    pub fn create_order(env: Env, owner: Address, order_id: u64, amount: i128) {
        owner.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let payload = OrderPayload {
            amount,
            timestamp: env.ledger().timestamp(),
        };
        env.events().publish(
            (
                symbol_short!("order"),
                symbol_short!("created"),
                owner,
                order_id,
            ),
            payload,
        );
    }

    /// Emits a `settled` event indexed by `(Symbol("order"), Symbol("settled"), owner, order_id)`.
    pub fn settle_order(env: Env, owner: Address, order_id: u64, amount: i128) {
        owner.require_auth();
        let payload = OrderPayload {
            amount,
            timestamp: env.ledger().timestamp(),
        };
        env.events().publish(
            (
                symbol_short!("order"),
                symbol_short!("settled"),
                owner,
                order_id,
            ),
            payload,
        );
    }

    /// Emits a custom category audit event indexed by `(Symbol("audit"), category, actor)`.
    pub fn record_audit(env: Env, actor: Address, category: Symbol, code: u32) {
        actor.require_auth();
        env.events()
            .publish((symbol_short!("audit"), category, actor), code);
    }
}
