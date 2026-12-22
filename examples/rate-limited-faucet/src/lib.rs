#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimState {
    pub window_start: u64,
    pub claimed_in_window: i128,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Token,
    MaxPerWindow,
    WindowSeconds,
    Claim(Address),
}

/// Rate-limited token faucet enforcing per-address, per-time-window claim caps.
#[contract]
#[derive(Default)]
pub struct RateLimitedFaucet;

#[contractimpl]
impl RateLimitedFaucet {
    /// Configures the faucet token, maximum amount per window, and window length in seconds.
    pub fn initialize(env: Env, token: Address, max_per_window: i128, window_seconds: u64) {
        if env.storage().instance().has(&DataKey::Token) {
            panic!("already initialized");
        }
        if max_per_window <= 0 || window_seconds == 0 {
            panic!("invalid faucet parameters");
        }
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage()
            .instance()
            .set(&DataKey::MaxPerWindow, &max_per_window);
        env.storage()
            .instance()
            .set(&DataKey::WindowSeconds, &window_seconds);
    }

    /// Claims `amount` tokens for `recipient`, enforcing the per-address, per-window limit.
    pub fn claim(env: Env, recipient: Address, amount: i128) {
        recipient.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }

        let token: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .expect("not initialized");
        let max_per_window: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MaxPerWindow)
            .expect("not initialized");
        let window_seconds: u64 = env
            .storage()
            .instance()
            .get(&DataKey::WindowSeconds)
            .expect("not initialized");

        let now = env.ledger().timestamp();
        let key = DataKey::Claim(recipient.clone());
        let mut state = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(ClaimState {
                window_start: now,
                claimed_in_window: 0,
            });

        // Reset the window if the cooldown period has elapsed.
        if now.saturating_sub(state.window_start) >= window_seconds {
            state.window_start = now;
            state.claimed_in_window = 0;
        }

        if state.claimed_in_window + amount > max_per_window {
            panic!("rate limit exceeded for current window");
        }

        state.claimed_in_window += amount;
        env.storage().persistent().set(&key, &state);

        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &recipient,
            &amount,
        );
        env.events()
            .publish((symbol_short!("claim"), recipient), amount);
    }

    /// Returns the remaining claimable allowance for `recipient` at the current ledger timestamp.
    pub fn remaining_allowance(env: Env, recipient: Address) -> i128 {
        let max_per_window: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MaxPerWindow)
            .expect("not initialized");
        let window_seconds: u64 = env
            .storage()
            .instance()
            .get(&DataKey::WindowSeconds)
            .expect("not initialized");

        let now = env.ledger().timestamp();
        match env
            .storage()
            .persistent()
            .get::<DataKey, ClaimState>(&DataKey::Claim(recipient))
        {
            Some(state) if now.saturating_sub(state.window_start) < window_seconds => {
                max_per_window - state.claimed_in_window
            }
            _ => max_per_window,
        }
    }
}
