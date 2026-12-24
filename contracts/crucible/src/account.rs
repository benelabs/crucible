//! Account management for Soroban testing.
//!
//! Provides `AccountHandle` - a wrapper around a Soroban `Address` with
//! keypair signing support and balance helpers, and `AccountBuilder` for
//! easy pre-funded account creation.
//!
//! **Host-only:** All types in this module depend on [`MockEnv`] and `std`
//! and are intended exclusively for use in `#[cfg(test)]` contexts on the host.
//!
//! [`MockEnv`]: crate::env::MockEnv

use crate::env::{MockEnv, Stroops};
use crate::token::MockToken;
use soroban_sdk::Address;

/// A handle to a Soroban account used in tests.
#[derive(Clone)]
pub struct AccountHandle {
    mock_env: MockEnv,
    name: String,
    address: Address,
}

impl AccountHandle {
    /// Internal constructor for use by `AccountBuilder` or `MockEnv`.
    pub(crate) fn new(mock_env: MockEnv, name: String, address: Address) -> Self {
        Self {
            mock_env,
            name,
            address,
        }
    }

    /// Returns the account's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the account's address.
    pub fn address(&self) -> Address {
        self.address.clone()
    }

    /// Returns the account's XLM balance (in stroops).
    pub fn xlm_balance(&self) -> i128 {
        let xlm_address = self.mock_env.xlm_token_address()
            .expect("XLM token address not set in environment. Use MockToken::xlm(&env) or MockEnvBuilder::with_account to set it.");
        let xlm_token = MockToken::from_address(self.mock_env.inner(), xlm_address);
        xlm_token.balance(&self.address)
    }

    /// Returns the account's balance in a given token.
    ///
    /// Equivalent to `token.balance(&account.address())` — both query the
    /// same underlying token contract storage on the shared [`MockEnv`], so
    /// either form reflects the live balance, including amounts minted via
    /// [`MockToken::mint`](crate::token::MockToken::mint) after the account
    /// was created. Prefer this method when you already hold an
    /// `AccountHandle` and want to avoid re-deriving the address; prefer
    /// `token.balance(..)` when you only have the address.
    pub fn token_balance(&self, token: &MockToken) -> i128 {
        token.balance(&self.address)
    }

    /// Returns this account's current sequential transaction nonce.
    pub fn nonce(&self) -> u64 {
        self.mock_env.account_nonce(&self.address)
    }

    /// Returns this account's current nonce and advances it by `1`.
    pub fn next_nonce(&self) -> u64 {
        self.mock_env.next_nonce(&self.address)
    }
}

impl core::ops::Deref for AccountHandle {
    type Target = Address;

    fn deref(&self) -> &Self::Target {
        &self.address
    }
}

impl AsRef<Address> for AccountHandle {
    fn as_ref(&self) -> &Address {
        &self.address
    }
}

impl std::fmt::Debug for AccountHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Intentionally omit `mock_env` and any future signing material from debug output.
        f.debug_struct("AccountHandle")
            .field("name", &self.name)
            .field("address", &self.address)
            .finish()
    }
}

/// A builder for creating pre-funded accounts.
pub struct AccountBuilder<'env> {
    env: &'env MockEnv,
    name: String,
    xlm_balance: Stroops,
    token_balances: Vec<(&'env MockToken, i128)>,
}

impl<'env> AccountBuilder<'env> {
    /// Creates a new `AccountBuilder` for the given environment.
    ///
    /// The default name is auto-generated as `"unnamed_<N>"` using a counter
    /// owned by the `MockEnv`, preventing collisions when multiple unnamed
    /// accounts are built in the same environment without sharing state
    /// across parallel tests.
    pub fn new(env: &'env MockEnv) -> Self {
        let id = env.next_unnamed_account_id();
        Self {
            env,
            name: format!("unnamed_{}", id),
            xlm_balance: Stroops::from(0),
            token_balances: Vec::new(),
        }
    }

    /// Sets the name of the account for later retrieval via `MockEnv::account(name)`.
    pub fn name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    /// Funds the account with the given amount of XLM.
    pub fn fund_xlm(mut self, amount: Stroops) -> Self {
        self.xlm_balance = amount;
        self
    }

    /// Funds the account with the given amount of a specific token.
    ///
    /// # Panics
    /// Panics if `amount` is negative.
    pub fn fund_token(mut self, token: &'env MockToken, amount: i128) -> Self {
        assert!(
            amount >= 0,
            "Token funding amount cannot be negative: {}",
            amount
        );
        self.token_balances.push((token, amount));
        self
    }

    /// Builds the account, registering it in the environment and funding it.
    pub fn build(self) -> AccountHandle {
        // 1. Create a mock auth contract for the account (represented as an address)
        let address = self
            .env
            .inner()
            .register(soroban_sdk::testutils::MockAuthContract {}, ());

        // 2. Fund XLM if requested
        if self.xlm_balance.as_stroops() > 0 {
            let xlm = MockToken::xlm(self.env);
            xlm.mint(&address, self.xlm_balance.as_stroops());
        }

        // 3. Fund other tokens
        for (token, amount) in self.token_balances {
            token.mint(&address, amount);
        }

        let name = if self.name.is_empty() {
            format!("unnamed_{}", self.env.next_unnamed_account_id())
        } else {
            self.name.clone()
        };
        // 4. Register in MockEnv
        self.env.register_account(&name, address.clone());

        AccountHandle::new(self.env.clone(), name, address)
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn test_account_creation_and_funding() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::xlm(100))
            .with_account("bob", Stroops::xlm(50))
            .build();

        let alice = env.account("alice");
        let bob = env.account("bob");

        assert_eq!(alice.xlm_balance(), Stroops::xlm(100).as_stroops());
        assert_eq!(bob.xlm_balance(), Stroops::xlm(50).as_stroops());
    }

    #[test]
    fn test_mock_env_create_accounts_funds_and_registers_batch() {
        let env = MockEnv::default();
        let accounts =
            env.create_accounts([("alice", Stroops::xlm(100)), ("bob", Stroops::xlm(50))]);

        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].name(), "alice");
        assert_eq!(accounts[0].xlm_balance(), Stroops::xlm(100).as_stroops());
        assert_eq!(accounts[1].name(), "bob");
        assert_eq!(accounts[1].xlm_balance(), Stroops::xlm(50).as_stroops());
        assert_eq!(env.account("alice").address(), accounts[0].address());
        assert_eq!(env.account("bob").address(), accounts[1].address());
    }

    #[test]
    fn test_mock_env_create_accounts_rejects_duplicate_batch_before_creation() {
        let env = MockEnv::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            env.create_accounts([("alice", Stroops::xlm(100)), ("alice", Stroops::xlm(50))])
        }));

        assert!(result.is_err());
        let accounts = env.create_accounts([("alice", Stroops::xlm(100))]);
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].xlm_balance(), Stroops::xlm(100).as_stroops());
    }

    #[test]
    fn test_token_transfer_between_accounts() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::xlm(100))
            .with_account("bob", Stroops::xlm(100))
            .build();
        env.mock_all_auths();

        let alice = env.account("alice");
        let bob = env.account("bob");
        let xlm = MockToken::xlm(&env);

        // Perform transfer using the addresses
        xlm.transfer(&*alice, &*bob, 20_000_000);

        assert_eq!(alice.xlm_balance(), 980_000_000);
        assert_eq!(bob.xlm_balance(), 1_020_000_000);
    }

    #[test]
    fn test_account_handle_clone() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::xlm(100))
            .build();

        let alice = env.account("alice");
        let cloned = alice.clone();

        assert_eq!(cloned.name(), alice.name());
        assert_eq!(cloned.address(), alice.address());
        assert_eq!(cloned.xlm_balance(), alice.xlm_balance());
    }

    #[test]
    fn test_account_handle_debug_omits_sensitive_fields() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::xlm(100))
            .build();

        let alice = env.account("alice");
        let debug = format!("{alice:?}");

        assert!(debug.contains("alice"));
        assert!(debug.contains("AccountHandle"));
        assert!(!debug.contains("mock_env"));
    }

    #[test]
    fn test_account_builder_fluent() {
        let env = MockEnv::builder().build();
        let usdc = MockToken::new(&env, "USDC", 6);

        let charlie = AccountBuilder::new(&env)
            .name("charlie")
            .fund_xlm(Stroops::xlm(10))
            .fund_token(&usdc, 1000)
            .build();

        assert_eq!(charlie.xlm_balance(), Stroops::xlm(10).as_stroops());
        assert_eq!(charlie.token_balance(&usdc), 1000);

        // Should be retrievable from env
        let charlie_ref = env.account("charlie");
        assert_eq!(charlie_ref.address(), charlie.address());
    }

    #[test]
    fn test_token_balance_reflects_mint_after_account_creation() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::xlm(1_000))
            .build();

        let usdc = MockToken::new(&env, "USDC", 6);
        let alice = env.account("alice");

        // Mint happens after the account handle already exists.
        usdc.mint(&alice.address(), 5_000_000);

        assert_eq!(alice.token_balance(&usdc), 5_000_000);
        // Both query paths must agree.
        assert_eq!(usdc.balance(&alice.address()), 5_000_000);
    }

    #[test]
    #[should_panic(expected = "Token funding amount cannot be negative")]
    fn test_fund_token_rejects_negative_amount() {
        let env = MockEnv::builder().build();
        let usdc = MockToken::new(&env, "USDC", 6);
        let _ = AccountBuilder::new(&env)
            .name("bad")
            .fund_token(&usdc, -1)
            .build();
    }

    #[test]
    fn test_unnamed_accounts_get_unique_names() {
        let env = MockEnv::builder().build();
        // Build multiple unnamed accounts — each should have a distinct name
        // and both should be independently retrievable from the env.
        let a = AccountBuilder::new(&env).fund_xlm(Stroops::xlm(1)).build();
        let b = AccountBuilder::new(&env).fund_xlm(Stroops::xlm(2)).build();

        // Names must differ.
        assert_ne!(a.name(), b.name());
        // Addresses must differ.
        assert_ne!(a.address(), b.address());
        // Both are retrievable from the env under their respective names.
        assert_eq!(env.account(a.name()).address(), a.address());
        assert_eq!(env.account(b.name()).address(), b.address());
    }
}

#[cfg(test)]
mod fixture_tests {
    use crate::fixture;
    use crate::prelude::*;
    use soroban_sdk::Address;

    #[fixture]
    struct AccountsFixture {
        pub env: MockEnv,
        pub alice: AccountHandle,
        pub bob: AccountHandle,
    }

    impl AccountsFixture {
        pub fn setup() -> Self {
            let env = MockEnv::builder()
                .with_account("alice", Stroops::xlm(100))
                .with_account("bob", Stroops::xlm(50))
                .build();

            Self {
                alice: env.account("alice"),
                bob: env.account("bob"),
                env,
            }
        }
    }

    fn account_address(handle: AccountHandle) -> Address {
        handle.address()
    }

    #[test]
    fn fixture_with_account_handles_supports_debug_clone_and_reset() {
        let mut fixture = AccountsFixture::setup();

        let alice_addr = account_address(fixture.alice.clone());
        assert_eq!(alice_addr, fixture.alice.address());
        assert_eq!(
            fixture.env.account("alice").address(),
            fixture.alice.address()
        );

        let debug = format!("{fixture:?}");
        assert!(debug.contains("alice"));
        assert!(debug.contains("bob"));

        fixture.reset();
        assert_eq!(fixture.alice.xlm_balance(), Stroops::xlm(100).as_stroops());
        assert_eq!(fixture.bob.xlm_balance(), Stroops::xlm(50).as_stroops());
    }
}
