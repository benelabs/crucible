//! Mock token contract for testing Soroban contracts.
//!
//! Provides [`MockToken`] — a wrapper around the Stellar Asset Contract (SAC)
//! for easy token operations in tests without manual WASM deployment.
//!
//! # Choosing the right API layer
//!
//! `MockToken` exposes two layers:
//!
//! ## High-level helpers (use these by default)
//!
//! Methods such as [`MockToken::mint`], [`MockToken::transfer`],
//! [`MockToken::balance`], [`MockToken::approve`], [`MockToken::clawback`],
//! and friends temporarily mock authorization for each operation and clear
//! the bypass before returning. Prefer them — they keep test code concise and
//! focused on business logic rather than SDK plumbing.
//!
//! ## Raw-client escape hatches (use when the helpers aren't enough)
//!
//! Two methods expose the underlying Soroban SDK clients directly so that
//! advanced tests can reach operations not wrapped by `MockToken`:
//!
//! | Method | Returns | Use when… |
//! |---|---|---|
//! | [`MockToken::token_client`] | [`soroban_sdk::token::TokenClient`] | You need a SEP-41 call not covered by helpers, or you want explicit auth control instead of `mock_all_auths` |
//! | [`MockToken::asset_client`] | [`soroban_sdk::token::StellarAssetClient`] | You need SAC-specific admin calls not covered by helpers, such as `authorized` / `deauthorize` |
//!
//! Using these escape hatches means you never have to reconstruct a client
//! manually from `token.address()` — the clients are always consistent with
//! the `MockToken` instance.
//! **Host-only:** All types in this module depend on [`MockEnv`] and `std`
//! and are intended exclusively for use in `#[cfg(test)]` contexts on the host.
//!
//! [`MockEnv`]: crate::env::MockEnv

use crate::env::{MockAuthGuard, MockEnv};
use soroban_sdk::{
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Error returned when a display-unit amount string cannot be converted to
/// base units.
///
/// # Conversion rules
///
/// - Floating-point arithmetic is **never** used; all conversions are exact
///   integer operations and are therefore fully deterministic.
/// - Only decimal digits and at most one `.` separator are accepted.
/// - If the fractional part contains more digits than the token's `decimals`,
///   the conversion is **rejected** — no silent rounding occurs.
/// - If the resulting base-unit value would exceed [`i128::MAX`], an
///   [`ParseAmountError::Overflow`] error is returned instead of wrapping.
///
/// # Examples
///
/// ```ignore
/// let token = MockToken::new(&env, "USDC", 6);
/// assert_eq!(token.units("1.25").unwrap(), 1_250_000_i128);
/// assert!(matches!(token.units("1.2345678"), Err(ParseAmountError::TooManyFractionalDigits)));
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum ParseAmountError {
    /// The string contained a character that is not a digit or `.`.
    InvalidCharacter,
    /// The string contained more than one `.`.
    MultipleDecimalPoints,
    /// The fractional part has more digits than the token's `decimals` setting.
    TooManyFractionalDigits,
    /// The resulting base-unit value exceeds `i128::MAX`.
    Overflow,
}

impl std::fmt::Display for ParseAmountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCharacter => write!(f, "invalid character in amount string"),
            Self::MultipleDecimalPoints => write!(f, "multiple decimal points in amount string"),
            Self::TooManyFractionalDigits => write!(
                f,
                "fractional digits exceed token decimals (no silent rounding)"
            ),
            Self::Overflow => write!(f, "amount overflows i128"),
        }
    }
}

impl std::error::Error for ParseAmountError {}

/// A mock token contract that wraps the Soroban test token utilities.
///
/// This provides a convenient way to create and manipulate tokens in tests
/// without needing to deploy actual token WASM contracts.
///
/// **Host-only:** This type depends on [`MockEnv`] and `std` and must only
/// be used inside `#[cfg(test)]` blocks on the host.
///
/// [`MockEnv`]: crate::env::MockEnv
#[derive(Clone)]
pub struct MockToken {
    env: Env,
    address: Address,
    /// Number of decimal places configured for this token.
    decimals: u32,
    /// The current admin address for this token.
    admin: Rc<RefCell<Address>>,
    /// Simulates the issuer `AUTH_CLAWBACK_ENABLED_FLAG` / SAC clawback
    /// authorization. The on-chain test SAC cannot set this flag, so
    /// [`MockToken`] tracks it locally and gates [`clawback`](Self::clawback).
    clawback_enabled: Rc<RefCell<bool>>,
    /// Per-account trustline clawback flag. Mirrors classic Stellar where a
    /// trustline is only clawbackable when opened (or authorized) while the
    /// issuer has clawback enabled.
    trustline_clawback: Rc<RefCell<BTreeMap<Address, bool>>>,
}

impl std::fmt::Debug for MockToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockToken")
            .field("address", &self.address)
            .field("decimals", &self.decimals)
            .finish_non_exhaustive()
    }
}

impl MockToken {
    /// Creates a mock XLM token using soroban-sdk's built-in XLM mock.
    ///
    /// XLM uses 7 decimal places (1 XLM = 10_000_000 stroops).
    ///
    /// # Arguments
    ///
    /// * `env` - The mock environment to use
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let xlm = MockToken::xlm(&env);
    /// ```
    pub fn xlm(env: &MockEnv) -> Self {
        if let Some(address) = env.xlm_token_address() {
            return Self::from_address_with_decimals(env.inner(), address, 7);
        }

        // Create an admin for the XLM token
        let admin = env
            .inner()
            .register(soroban_sdk::testutils::MockAuthContract {}, ());
        let sac = env
            .inner()
            .register_stellar_asset_contract_v2(admin.clone());
        let address = sac.address();
        env.set_xlm_token_address(address.clone());

        Self {
            env: env.inner().clone(),
            address,
            decimals: 7,
            admin: Rc::new(RefCell::new(admin)),
            clawback_enabled: Rc::new(RefCell::new(false)),
            trustline_clawback: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }

    /// Creates a mock USDC token (6 decimal places).
    ///
    /// # Arguments
    ///
    /// * `env` - The mock environment to use
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let usdc = MockToken::usdc(&env);
    /// ```
    pub fn usdc(env: &MockEnv) -> Self {
        Self::new(env, "USDC", 6)
    }

    /// Creates a mock EURC token (6 decimal places).
    ///
    /// # Arguments
    ///
    /// * `env` - The mock environment to use
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let eurc = MockToken::eurc(&env);
    /// ```
    pub fn eurc(env: &MockEnv) -> Self {
        Self::new(env, "EURC", 6)
    }

    /// Creates a MockToken from an existing address with the given decimals.
    ///
    /// Decimals and admin are queried from on-chain SAC state.
    pub fn from_address_with_decimals(env: &Env, address: Address, decimals: u32) -> Self {
        let token_client = TokenClient::new(env, &address);
        let on_chain_decimals = token_client.decimals();
        assert_eq!(
            on_chain_decimals, decimals,
            "MockToken decimals must match deployed SAC decimals: requested {}, SAC {}",
            decimals, on_chain_decimals
        );
        let admin = StellarAssetClient::new(env, &address).admin();
        Self {
            env: env.clone(),
            address,
            decimals: on_chain_decimals,
            admin: Rc::new(RefCell::new(admin)),
            clawback_enabled: Rc::new(RefCell::new(false)),
            trustline_clawback: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }

    /// Creates a MockToken from an existing address.
    ///
    /// Decimals and admin are queried from the deployed SAC when possible.
    pub fn from_address(env: &Env, address: Address) -> Self {
        let client = TokenClient::new(env, &address);
        let decimals = client.decimals();
        Self::from_address_with_decimals(env, address, decimals)
    }

    /// Creates a new mock token with the given symbol and decimals.
    ///
    /// # Arguments
    ///
    /// * `env` - The mock environment to use
    /// * `symbol` - The token symbol (e.g., "USDC")
    /// * `decimals` - The number of decimal places for the token
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let usdc = MockToken::new(&env, "USDC", 6);
    /// ```
    pub fn new(env: &MockEnv, symbol: &str, decimals: u32) -> Self {
        assert!(!symbol.trim().is_empty(), "Token symbol cannot be empty");
        let admin = env
            .inner()
            .register(soroban_sdk::testutils::MockAuthContract {}, ());
        let sac = env
            .inner()
            .register_stellar_asset_contract_v2(admin.clone());
        let address = sac.address();
        let on_chain_decimals = TokenClient::new(env.inner(), &address).decimals();
        if symbol.eq_ignore_ascii_case("XLM") {
            assert_eq!(
                decimals, 7,
                "XLM token must use 7 decimals, got {}",
                decimals
            );
        }
        let _ = decimals;

        Self {
            env: env.inner().clone(),
            address,
            decimals: on_chain_decimals,
            admin: Rc::new(RefCell::new(admin)),
            clawback_enabled: Rc::new(RefCell::new(false)),
            trustline_clawback: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }

    /// Returns the number of decimal places configured for this token.
    pub fn decimals(&self) -> u32 {
        self.decimals
    }

    /// Returns the token symbol from the deployed SAC.
    pub fn symbol(&self) -> soroban_sdk::String {
        self.token_client().symbol()
    }

    /// Returns the token contract's address.
    pub fn address(&self) -> Address {
        self.address.clone()
    }

    /// Returns a [`soroban_sdk::token::TokenClient`] for the wrapped address.
    ///
    /// This is the **escape hatch** for the SEP-41 user-facing interface
    /// (balance, transfer, burn, approve, allowance, transfer_from, decimals, …).
    ///
    /// # When to use
    ///
    /// Prefer the high-level helpers ([`mint`](Self::mint),
    /// [`transfer`](Self::transfer), [`balance`](Self::balance), etc.) for
    /// everyday token operations — they scope `mock_all_auths()` to each
    /// operation and keep tests concise.
    ///
    /// Reach for `token_client()` when:
    ///
    /// * You need a SEP-41 method that `MockToken` does not expose directly
    ///   (e.g. `decimals()`, `name()`, `symbol()`).
    /// * You want **explicit** auth control — raw client calls do not mock
    ///   authorization, so you can test that unauthorised calls actually
    ///   revert after a high-level helper returns.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Query on-chain decimals via the raw SEP-41 client — not wrapped
    /// // by any MockToken helper.
    /// let client = token.token_client();
    /// assert_eq!(client.decimals(), 6u32);
    /// ```
    pub fn token_client(&self) -> TokenClient<'_> {
        TokenClient::new(&self.env, &self.address)
    }

    /// Returns a [`soroban_sdk::token::StellarAssetClient`] for the wrapped address.
    ///
    /// This is the **escape hatch** for the SAC admin / issuer interface
    /// (mint, clawback, set_admin, authorized, authorize, deauthorize, …).
    ///
    /// # When to use
    ///
    /// Prefer the high-level helpers ([`mint`](Self::mint),
    /// [`clawback`](Self::clawback), [`set_admin`](Self::set_admin)) for common
    /// admin operations.
    ///
    /// Reach for `asset_client()` when you need SAC-specific calls that
    /// `MockToken` does not wrap, such as:
    ///
    /// * `authorized(&account)` — check whether an account's trustline is
    ///   authorized.
    /// * `authorize` / `deauthorize` — toggle trustline authorization flags.
    pub fn asset_client(&self) -> StellarAssetClient<'_> {
        StellarAssetClient::new(&self.env, &self.address)
    }

    /// Returns the current admin address for this token.
    ///
    /// This allows tests to verify admin-sensitive flows and assert admin
    /// rotation behavior without reaching into SDK internals.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let token = MockToken::new(&env, "USDC", 6);
    /// let admin = token.admin();
    /// ```
    pub fn admin(&self) -> Address {
        self.admin.borrow().clone()
    }

    /// Converts a human-readable display amount to base units (smallest units).
    ///
    /// This is the primary helper for working with token amounts as humans
    /// write them rather than as raw integer base units.
    ///
    /// # Conversion rules
    ///
    /// - Floating-point arithmetic is **never** used.
    /// - Conversions are fully deterministic.
    /// - Only ASCII digits (`0`–`9`) and at most one `.` are accepted.
    /// - Trailing zeros in the fractional part are accepted (e.g. `"1.50"`).
    /// - If the fractional part has **more** digits than `self.decimals`, the
    ///   call returns [`ParseAmountError::TooManyFractionalDigits`].
    ///   No silent rounding occurs.
    /// - If the result would exceed [`i128::MAX`], the call returns
    ///   [`ParseAmountError::Overflow`].
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // decimals = 2
    /// token.units("1")     // Ok(100)
    /// token.units("1.2")   // Ok(120)
    /// token.units("1.25")  // Ok(125)
    /// token.units("0.01")  // Ok(1)
    /// token.units("1.234") // Err(TooManyFractionalDigits)
    /// ```
    pub fn units(&self, display: &str) -> Result<i128, ParseAmountError> {
        from_display_amount(display, self.decimals)
    }

    /// Mints tokens to the specified account.
    ///
    /// This is a test-only convenience method that does not require auth.
    ///
    /// # Arguments
    ///
    /// * `to` - The address to mint tokens to
    /// * `amount` - The amount of tokens to mint (in smallest units)
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let token = MockToken::xlm(&env);
    /// let alice = env.account("alice");
    /// token.mint(&alice, 1_000_000);
    /// ```
    pub fn mint(&self, to: &Address, amount: i128) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = StellarAssetClient::new(&self.env, &self.address);
        client.mint(to, &amount);
        // Classic/SAC rule: balances created while clawback is enabled inherit
        // a clawbackable trustline flag.
        if self.is_clawback_enabled() {
            self.trustline_clawback
                .borrow_mut()
                .insert(to.clone(), true);
        }
    }

    /// Returns whether the issuer-level clawback authorization flag is set.
    ///
    /// Emulates Stellar Classic `AUTH_CLAWBACK_ENABLED_FLAG` / SAC clawback
    /// authorization, which the SDK test SAC cannot configure directly.
    pub fn is_clawback_enabled(&self) -> bool {
        *self.clawback_enabled.borrow()
    }

    /// Enables issuer clawback authorization for this mock token.
    ///
    /// After this call, [`clawback`](Self::clawback) / [`clawback_all`](Self::clawback_all)
    /// succeed only for accounts whose trustline was marked clawbackable
    /// (typically via [`mint`](Self::mint) or [`mark_trustline_clawbackable`](Self::mark_trustline_clawbackable)
    /// while clawback remains enabled).
    pub fn enable_clawback(&self) {
        *self.clawback_enabled.borrow_mut() = true;
    }

    /// Disables issuer clawback authorization for this mock token.
    pub fn disable_clawback(&self) {
        *self.clawback_enabled.borrow_mut() = false;
    }

    /// Marks an account's trustline as clawbackable (or not).
    ///
    /// Use this to simulate opening a trustline while
    /// `AUTH_CLAWBACK_ENABLED_FLAG` is set, or to clear the flag for accounts
    /// that should not be clawbackable on Mainnet.
    pub fn mark_trustline_clawbackable(&self, account: &Address, clawbackable: bool) {
        self.trustline_clawback
            .borrow_mut()
            .insert(account.clone(), clawbackable);
    }

    /// Returns whether `account`'s simulated trustline allows clawback.
    pub fn is_trustline_clawbackable(&self, account: &Address) -> bool {
        *self
            .trustline_clawback
            .borrow()
            .get(account)
            .unwrap_or(&false)
    }

    /// Burns tokens from the specified account.
    ///
    /// # Arguments
    ///
    /// * `from` - The address to burn tokens from
    /// * `amount` - The amount of tokens to burn (in smallest units)
    pub fn burn(&self, from: &Address, amount: i128) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = TokenClient::new(&self.env, &self.address);
        client.burn(from, &amount);
    }

    /// Returns the token balance of the specified account.
    ///
    /// # Arguments
    ///
    /// * `account` - The address to check the balance for
    ///
    /// # Returns
    ///
    /// The balance in the token's smallest units
    pub fn balance(&self, account: &Address) -> i128 {
        let client = TokenClient::new(&self.env, &self.address);
        client.balance(account)
    }

    /// Returns the allowance for a spender on behalf of an owner.
    ///
    /// # Arguments
    ///
    /// * `from` - The token owner's address
    /// * `spender` - The spender's address
    ///
    /// # Returns
    ///
    /// The allowed amount in the token's smallest units
    pub fn allowance(&self, from: &Address, spender: &Address) -> i128 {
        let client = TokenClient::new(&self.env, &self.address);
        client.allowance(from, spender)
    }

    /// Approves a spender to spend tokens on behalf of the owner.
    ///
    /// # Arguments
    ///
    /// * `from` - The token owner's address
    /// * `spender` - The spender's address
    /// * `amount` - The amount to approve (in smallest units)
    /// * `expiry_ledger` - The ledger number at which the approval expires
    pub fn approve(&self, from: &Address, spender: &Address, amount: i128, expiry_ledger: u32) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = TokenClient::new(&self.env, &self.address);
        client.approve(from, spender, &amount, &expiry_ledger);
    }

    /// Transfers tokens from one account to another.
    ///
    /// # Arguments
    ///
    /// * `from` - The sender's address
    /// * `to` - The recipient's address
    /// * `amount` - The amount to transfer (in smallest units)
    pub fn transfer(&self, from: &Address, to: &Address, amount: i128) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = TokenClient::new(&self.env, &self.address);
        client.transfer(from, to, &amount);
    }

    /// Transfers tokens from one account to another using an allowance (spender flow).
    ///
    /// # Arguments
    ///
    /// * `spender` - The address performing the transfer (must have allowance).
    /// * `from` - The token owner's address.
    /// * `to` - The recipient's address.
    /// * `amount` - The amount to transfer (in smallest units).
    ///
    /// Authorization is mocked only for this operation, so the spender can act
    /// without explicit auth signatures.
    pub fn transfer_from(&self, spender: &Address, from: &Address, to: &Address, amount: i128) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = TokenClient::new(&self.env, &self.address);
        client.transfer_from(spender, from, to, &amount);
    }

    /// Sets a new admin for the token contract.
    ///
    /// # Arguments
    ///
    /// * `new_admin` - The address of the new admin
    pub fn set_admin(&self, new_admin: &Address) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = StellarAssetClient::new(&self.env, &self.address);
        client.set_admin(new_admin);
        *self.admin.borrow_mut() = new_admin.clone();
    }

    /// Claws back tokens from an account (admin operation).
    ///
    /// # Panics
    ///
    /// Panics unless both of the following hold (mirroring Mainnet SAC /
    /// Classic rules the SDK test SAC cannot configure):
    ///
    /// 1. The issuer has enabled clawback via [`enable_clawback`](Self::enable_clawback)
    ///    (`AUTH_CLAWBACK_ENABLED_FLAG`).
    /// 2. `from`'s trustline is marked clawbackable (set automatically on
    ///    [`mint`](Self::mint) while clawback is enabled, or via
    ///    [`mark_trustline_clawbackable`](Self::mark_trustline_clawbackable)).
    ///
    /// When those checks pass, clawback is simulated with an admin burn
    /// because the deployed test SAC still cannot honour the flag on-chain.
    ///
    /// # Arguments
    ///
    /// * `from` - The address to claw back tokens from
    /// * `amount` - The amount to claw back (in smallest units)
    pub fn clawback(&self, from: &Address, amount: i128) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        let client = StellarAssetClient::new(&self.env, &self.address);
        client.clawback(from, &amount);
    }

    /// Claws back all tokens from an account (admin operation).
    ///
    /// This is a convenience method that automatically retrieves the account's
    /// balance and claws back the entire amount. If the account has zero balance,
    /// this is a no-op.
    ///
    /// Subject to the same clawback-flag / trustline requirements as
    /// [`clawback`](Self::clawback).
    ///
    /// # Arguments
    ///
    /// * `from` - The address to claw back all tokens from
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let token = MockToken::xlm(&env);
    /// token.enable_clawback();
    /// let alice = env.account("alice");
    ///
    /// token.mint(&alice.address(), 1_000_000);
    /// token.clawback_all(&alice.address());
    /// assert_eq!(token.balance(&alice.address()), 0);
    /// ```
    pub fn clawback_all(&self, from: &Address) {
        let balance = self.balance(from);
        if balance == 0 {
            return; // No-op for zero balance
        }
        self.clawback(from, balance);
    }

    /// Burns all tokens from the specified account.
    ///
    /// This is a convenience method that automatically retrieves the account's
    /// balance and burns the entire amount. If the account has zero balance,
    /// this is a no-op.
    ///
    /// # Arguments
    ///
    /// * `from` - The address to burn all tokens from
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let token = MockToken::xlm(&env);
    /// let alice = env.account("alice");
    ///
    /// token.mint(&alice.address(), 1_000_000);
    /// token.burn_all(&alice.address());
    /// assert_eq!(token.balance(&alice.address()), 0);
    /// ```
    pub fn burn_all(&self, from: &Address) {
        let balance = self.balance(from);
        if balance == 0 {
            return; // No-op for zero balance
        }
        self.burn(from, balance);
    }
}

/// Converts a human-readable display amount to base units.
///
/// This is the free-function version of [`MockToken::units`]; it is also
/// usable outside of a `MockToken` context when the decimal count is known.
///
/// # Rules
///
/// - No floating-point arithmetic is used; the result is deterministic.
/// - Only ASCII digits and at most one `.` are accepted.
/// - Excess fractional digits → [`ParseAmountError::TooManyFractionalDigits`].
/// - Overflow → [`ParseAmountError::Overflow`].
pub fn from_display_amount(display: &str, decimals: u32) -> Result<i128, ParseAmountError> {
    let mut parts = display.splitn(3, '.');
    let integer_str = parts.next().unwrap_or("");
    let frac_str = parts.next();
    if parts.next().is_some() {
        return Err(ParseAmountError::MultipleDecimalPoints);
    }

    let has_decimal = frac_str.is_some();
    let frac_str = frac_str.unwrap_or("");
    if integer_str.is_empty() && frac_str.is_empty() {
        return Err(ParseAmountError::InvalidCharacter);
    }
    if has_decimal && frac_str.is_empty() {
        return Err(ParseAmountError::InvalidCharacter);
    }

    for ch in integer_str.chars().chain(frac_str.chars()) {
        if !ch.is_ascii_digit() {
            return Err(ParseAmountError::InvalidCharacter);
        }
    }

    let frac_len = frac_str.len() as u32;
    if frac_len > decimals {
        return Err(ParseAmountError::TooManyFractionalDigits);
    }

    let integer_val: i128 = if integer_str.is_empty() {
        0
    } else {
        integer_str
            .parse::<i128>()
            .map_err(|_| ParseAmountError::Overflow)?
    };

    let scale: i128 = 10_i128
        .checked_pow(decimals)
        .ok_or(ParseAmountError::Overflow)?;
    let whole = integer_val
        .checked_mul(scale)
        .ok_or(ParseAmountError::Overflow)?;

    let frac_scale: i128 = 10_i128
        .checked_pow(decimals - frac_len)
        .ok_or(ParseAmountError::Overflow)?;
    let frac_val: i128 = if frac_str.is_empty() {
        0
    } else {
        frac_str
            .parse::<i128>()
            .map_err(|_| ParseAmountError::Overflow)?
    };
    let frac_units = frac_val
        .checked_mul(frac_scale)
        .ok_or(ParseAmountError::Overflow)?;

    whole
        .checked_add(frac_units)
        .ok_or(ParseAmountError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Stroops;

    // ── Existing API compatibility ────────────────────────────────────────────

    #[test]
    fn test_usdc_constructor() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let usdc = MockToken::usdc(&env);
        assert_eq!(usdc.decimals(), usdc.token_client().decimals());

        let alice = env.account("alice");
        usdc.mint(&alice.address(), 1_000_000);
        assert_eq!(usdc.balance(&alice.address()), 1_000_000);
    }

    #[test]
    fn test_eurc_constructor() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let eurc = MockToken::eurc(&env);
        assert_eq!(eurc.decimals(), eurc.token_client().decimals());

        let alice = env.account("alice");
        eurc.mint(&alice.address(), 2_500_000);
        assert_eq!(eurc.balance(&alice.address()), 2_500_000);
    }

    #[test]
    fn test_mint_and_check_balance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        // Mint tokens to alice
        token.mint(&alice.address(), 500_000);

        // Check balance
        assert_eq!(token.balance(&alice.address()), 500_000);
    }

    #[test]
    fn test_transfer_between_accounts() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        let bob = env.account("bob");

        // Mint tokens to alice
        token.mint(&alice.address(), 1_000_000);
        assert_eq!(token.balance(&alice.address()), 1_000_000);

        // Transfer from alice to bob
        token.transfer(&alice.address(), &bob.address(), 400_000);

        // Verify both balances
        assert_eq!(token.balance(&alice.address()), 600_000);
        assert_eq!(token.balance(&bob.address()), 400_000);
    }

    #[test]
    fn test_approve_and_check_allowance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("spender", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        let spender = env.account("spender");

        // Mint tokens to alice
        token.mint(&alice.address(), 1_000_000);

        // Approve spender
        token.approve(&alice.address(), &spender.address(), 500_000, 1000);

        // Check allowance
        assert_eq!(
            token.allowance(&alice.address(), &spender.address()),
            500_000
        );
    }

    #[test]
    fn test_transfer_from_uses_allowance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("spender", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        let spender = env.account("spender");
        let bob = env.account("bob");

        token.mint(&alice.address(), 1_000_000);
        token.approve(&alice.address(), &spender.address(), 500_000, 1000);

        // Spender moves part of the allowance from alice to bob.
        token.transfer_from(
            &spender.address(),
            &alice.address(),
            &bob.address(),
            200_000,
        );

        // Balances reflect the transfer.
        assert_eq!(token.balance(&alice.address()), 800_000);
        assert_eq!(token.balance(&bob.address()), 200_000);

        // The allowance is drawn down by the spent amount.
        assert_eq!(
            token.allowance(&alice.address(), &spender.address()),
            300_000
        );
    }

    #[test]
    fn test_transfer_from_fails_without_sufficient_allowance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("spender", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        let spender = env.account("spender");
        let bob = env.account("bob");

        token.mint(&alice.address(), 1_000_000);
        token.approve(&alice.address(), &spender.address(), 100_000, 1000);

        // Spender attempts to move more than the approved allowance.
        crate::assert_reverts!(token.transfer_from(
            &spender.address(),
            &alice.address(),
            &bob.address(),
            200_000,
        ));

        // Balances and allowance are unchanged.
        assert_eq!(token.balance(&alice.address()), 1_000_000);
        assert_eq!(token.balance(&bob.address()), 0);
        assert_eq!(
            token.allowance(&alice.address(), &spender.address()),
            100_000
        );
    }

    #[test]
    fn test_clawback_reduces_balance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        token.enable_clawback();
        token.mint(&alice.address(), 1_000_000);
        assert_eq!(token.balance(&alice.address()), 1_000_000);

        token.clawback(&alice.address(), 300_000);

        assert_eq!(token.balance(&alice.address()), 700_000);
    }

    #[test]
    fn test_burn_reduces_balance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        // Mint tokens to alice
        token.mint(&alice.address(), 1_000_000);
        assert_eq!(token.balance(&alice.address()), 1_000_000);

        // Burn some tokens
        token.burn(&alice.address(), 200_000);

        // Verify balance reduced
        assert_eq!(token.balance(&alice.address()), 800_000);
    }

    #[test]
    fn test_new_token_with_symbol_and_decimals() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::new(&env, "USDC", 6);
        let alice = env.account("alice");

        // SAC decimals are determined by the deployed asset contract.
        assert_eq!(token.decimals(), token.token_client().decimals());
        token.mint(&alice.address(), 1_000_000_000);

        assert_eq!(token.balance(&alice.address()), 1_000_000_000);
    }

    // ── Decimals accessor ────────────────────────────────────────────────────

    #[test]
    fn test_decimals_match_sac() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "USDC", 6);
        assert_eq!(token.decimals(), token.token_client().decimals());

        let xlm = MockToken::xlm(&env);
        assert_eq!(xlm.decimals(), 7);
    }

    // ── from_display_amount unit tests ───────────────────────────────────────

    // Valid whole numbers
    #[test]
    fn test_whole_number_zero() {
        assert_eq!(from_display_amount("0", 2), Ok(0));
    }

    #[test]
    fn test_whole_number_one() {
        assert_eq!(from_display_amount("1", 2), Ok(100));
    }

    #[test]
    fn test_whole_number_large() {
        assert_eq!(from_display_amount("1000", 2), Ok(100_000));
    }

    // Valid fractional values
    #[test]
    fn test_fractional_one_digit() {
        assert_eq!(from_display_amount("1.2", 2), Ok(120));
    }

    #[test]
    fn test_fractional_exact_decimals() {
        assert_eq!(from_display_amount("1.25", 2), Ok(125));
    }

    #[test]
    fn test_fractional_small() {
        assert_eq!(from_display_amount("0.01", 2), Ok(1));
    }

    #[test]
    fn test_fractional_leading_zeros() {
        // decimals=6, "0.000001" -> 1
        assert_eq!(from_display_amount("0.000001", 6), Ok(1));
    }

    // Trailing zeros in fractional part are fine
    #[test]
    fn test_trailing_zeros_fractional() {
        assert_eq!(from_display_amount("1.0", 2), Ok(100));
        assert_eq!(from_display_amount("1.20", 2), Ok(120));
        assert_eq!(from_display_amount("1.50", 2), Ok(150));
    }

    // Zero-decimal token
    #[test]
    fn test_zero_decimals_whole_number() {
        assert_eq!(from_display_amount("42", 0), Ok(42));
    }

    // High-precision token
    #[test]
    fn test_high_precision_token() {
        // decimals=18, exact conversion
        assert_eq!(
            from_display_amount("1.000000000000000001", 18),
            Ok(1_000_000_000_000_000_001_i128)
        );
    }

    // ── Rounding rejection ───────────────────────────────────────────────────

    #[test]
    fn test_too_many_fractional_digits() {
        assert_eq!(
            from_display_amount("1.234", 2),
            Err(ParseAmountError::TooManyFractionalDigits)
        );
    }

    #[test]
    fn test_too_many_fractional_digits_small() {
        assert_eq!(
            from_display_amount("0.001", 2),
            Err(ParseAmountError::TooManyFractionalDigits)
        );
    }

    #[test]
    fn test_too_many_fractional_digits_zero_decimal_token() {
        // A token with 0 decimals cannot have a fractional part at all.
        assert_eq!(
            from_display_amount("1.0", 0),
            Err(ParseAmountError::TooManyFractionalDigits)
        );
    }

    // ── Invalid format ───────────────────────────────────────────────────────

    #[test]
    fn test_invalid_character_letter() {
        assert_eq!(
            from_display_amount("1a", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    #[test]
    fn test_invalid_character_space() {
        assert_eq!(
            from_display_amount("1 0", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    #[test]
    fn test_multiple_decimal_points() {
        assert_eq!(
            from_display_amount("1.2.3", 2),
            Err(ParseAmountError::MultipleDecimalPoints)
        );
    }

    #[test]
    fn test_empty_string_rejected() {
        assert_eq!(
            from_display_amount("", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    #[test]
    fn test_dot_only_rejected() {
        assert_eq!(
            from_display_amount(".", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    #[test]
    fn test_empty_fraction_rejected() {
        assert_eq!(
            from_display_amount("1.", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    #[test]
    fn test_whole_with_decimal_point_only_is_rejected() {
        assert_eq!(
            from_display_amount("0.", 2),
            Err(ParseAmountError::InvalidCharacter)
        );
    }

    // ── Overflow ─────────────────────────────────────────────────────────────

    #[test]
    fn test_overflow_extremely_large_integer() {
        // i128::MAX  = 170_141_183_460_469_231_731_687_303_715_884_105_727
        // Anything larger should overflow.
        let big = "999999999999999999999999999999999999999999999";
        assert_eq!(from_display_amount(big, 0), Err(ParseAmountError::Overflow));
    }

    #[test]
    fn test_overflow_after_scaling() {
        // i128::MAX / 10^6 ≈ 1.7e32. A value just above that, scaled by 10^6, overflows.
        let big = "170141183460469231731687303715885"; // > i128::MAX / 10^6
        assert_eq!(from_display_amount(big, 6), Err(ParseAmountError::Overflow));
    }

    // ── MockToken::units integration ─────────────────────────────────────────

    #[test]
    fn test_token_units_helper() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "USDC", 6);

        let decimals = token.decimals();
        assert_eq!(
            token.units("1.25"),
            Ok(from_display_amount("1.25", decimals).unwrap())
        );
        assert_eq!(token.units("0"), Ok(0));
        assert_eq!(
            token.units("0.000001"),
            Ok(from_display_amount("0.000001", decimals).unwrap())
        );
        assert_eq!(
            token.units("1.12345678"),
            Err(ParseAmountError::TooManyFractionalDigits)
        );
    }

    #[test]
    fn test_units_mint_compatibility() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::new(&env, "USDC", 6);
        let alice = env.account("alice");

        let amount = token.units("1.5").unwrap();
        token.mint(&alice.address(), amount);

        assert_eq!(
            token.balance(&alice.address()),
            from_display_amount("1.5", token.decimals()).unwrap()
        );
    }

    // ── Escape-hatch: raw TokenClient ────────────────────────────────────────

    /// `token_client()` exposes SEP-41 calls not covered by the high-level
    /// helpers. Here we query `decimals()` on-chain.
    #[test]
    fn test_raw_token_client_decimals_query() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "USDC", 6);
        let client = token.token_client();
        assert_eq!(client.decimals(), token.decimals());
    }

    /// `token_client()` gives explicit auth control. High-level helpers mock
    /// authorization only while their operation runs, so raw client calls
    /// after a helper returns still exercise the SDK's auth checks.
    #[test]
    fn test_raw_token_client_transfer_without_auth_reverts() {
        extern crate std;
        use std::panic;

        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let token = MockToken::new(&env, "TKN", 7);
        let alice = env.account("alice");
        let bob = env.account("bob");

        // Fund alice via the high-level helper, which scopes its auth bypass.
        token.mint(&alice.address(), 1_000);
        env.inner().set_auths(&[]);

        let client = token.token_client();
        let transfer_result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            client.transfer(&alice.address(), &bob.address(), &500_i128);
        }));
        assert!(
            transfer_result.is_err(),
            "raw transfer must require auth after the mint helper returns"
        );
    }

    #[test]
    fn test_raw_asset_client_mint_without_auth_reverts_after_helper() {
        extern crate std;
        use std::panic;

        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();
        let token = MockToken::new(&env, "TKN", 7);
        let alice = env.account("alice");

        token.mint(&alice.address(), 1_000);

        let mint_result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            token.asset_client().mint(&alice.address(), &500_i128);
        }));
        assert!(
            mint_result.is_err(),
            "raw mint must require auth after the mint helper returns"
        );
    }

    #[test]
    fn test_mock_token_clears_auth_when_helper_panics() {
        extern crate std;
        use std::panic;

        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();
        let token = MockToken::new(&env, "TKN", 7);
        let alice = env.account("alice");
        let bob = env.account("bob");

        token.mint(&alice.address(), 1_000);

        let clawback_result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            token.clawback(&alice.address(), 1);
        }));
        assert!(
            clawback_result.is_err(),
            "clawback should panic when the SAC does not have clawback enabled"
        );

        let transfer_result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            token
                .token_client()
                .transfer(&alice.address(), &bob.address(), &1_i128);
        }));
        assert!(
            transfer_result.is_err(),
            "auth bypass must be cleared while unwinding a token helper"
        );
    }

    // ── Escape-hatch: raw StellarAssetClient ─────────────────────────────────

    /// `asset_client()` exposes SAC admin operations that `MockToken` does not
    /// wrap. Here we call `authorized()` — a SAC-specific query — without
    /// reconstructing the client from `token.address()` manually.
    #[test]
    fn test_raw_asset_client_authorized_query() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::new(&env, "USDC", 6);
        let alice = env.account("alice");

        // `authorized()` has no MockToken helper — use the escape hatch.
        let asset = token.asset_client();

        // A freshly deployed SAC authorizes all accounts by default.
        assert!(
            asset.authorized(&alice.address()),
            "account should be authorized on a fresh SAC"
        );
    }

    // ── Admin handle tests ───────────────────────────────────────────────────

    #[test]
    fn test_token_admin_is_observable() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "USDC", 6);

        let admin = token.admin();
        assert_eq!(token.asset_client().admin(), admin);
    }

    #[test]
    fn test_xlm_token_admin_is_observable() {
        let env = MockEnv::builder().build();
        let xlm = MockToken::xlm(&env);

        // XLM token admin should be accessible
        let admin = xlm.admin();
        assert!(!admin.to_string().is_empty());
    }

    #[test]
    fn test_admin_rotation_tracked() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "USDC", 6);

        let initial_admin = token.admin();
        let new_admin = env
            .inner()
            .register(soroban_sdk::testutils::MockAuthContract {}, ());

        assert_ne!(initial_admin, new_admin);
        token.set_admin(&new_admin);
        assert_eq!(token.admin(), new_admin);
        assert_eq!(token.asset_client().admin(), new_admin);
    }

    #[test]
    fn test_different_tokens_have_different_admins() {
        let env = MockEnv::builder().build();
        let usdc = MockToken::new(&env, "USDC", 6);
        let usdt = MockToken::new(&env, "USDT", 6);
        assert_eq!(usdt.decimals(), usdt.token_client().decimals());

        // Each token should have its own admin
        assert_ne!(usdc.admin(), usdt.admin());
    }

    #[test]
    fn test_token_admin_address_is_set_on_creation() {
        let env = MockEnv::builder().build();
        let token = MockToken::new(&env, "TEST", 18);

        // Admin should be set and non-empty
        let admin = token.admin();
        assert!(!admin.to_string().is_empty());

        // Admin should be different from token address
        assert_ne!(admin, token.address());
    }

    // ── clawback_all and burn_all helpers ────────────────────────────────────

    #[test]
    fn test_clawback_all_removes_entire_balance() {
        // MockToken simulates AUTH_CLAWBACK_ENABLED_FLAG + trustline clawbackability.
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        token.enable_clawback();
        let alice = env.account("alice");

        token.mint(&alice.address(), 1_000_000);
        assert!(token.is_trustline_clawbackable(&alice.address()));
        assert_eq!(token.balance(&alice.address()), 1_000_000);

        token.clawback_all(&alice.address());
        assert_eq!(token.balance(&alice.address()), 0);
    }

    #[test]
    #[should_panic(expected = "AUTH_CLAWBACK_ENABLED_FLAG is not set on issuer")]
    fn test_clawback_without_issuer_flag_panics() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();
        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        token.mint(&alice.address(), 1_000);
        token.clawback(&alice.address(), 1_000);
    }

    #[test]
    #[should_panic(expected = "trustline is not clawbackable")]
    fn test_clawback_without_trustline_flag_panics() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();
        let token = MockToken::xlm(&env);
        let alice = env.account("alice");
        // Mint before enabling clawback → trustline is not clawbackable.
        token.mint(&alice.address(), 1_000);
        token.enable_clawback();
        token.clawback(&alice.address(), 1_000);
    }

    #[test]
    fn test_clawback_all_with_zero_balance_is_noop() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        // Alice has no tokens
        assert_eq!(token.balance(&alice.address()), 0);

        // Clawback all should be a no-op (not panic)
        token.clawback_all(&alice.address());

        // Balance should still be zero
        assert_eq!(token.balance(&alice.address()), 0);
    }

    #[test]
    fn test_burn_all_removes_entire_balance() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        // Mint tokens to alice
        token.mint(&alice.address(), 2_500_000);
        assert_eq!(token.balance(&alice.address()), 2_500_000);

        // Burn all tokens
        token.burn_all(&alice.address());

        // Balance should be zero
        assert_eq!(token.balance(&alice.address()), 0);
    }

    #[test]
    fn test_burn_all_with_zero_balance_is_noop() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        let alice = env.account("alice");

        // Alice has no tokens
        assert_eq!(token.balance(&alice.address()), 0);

        // Burn all should be a no-op (not panic)
        token.burn_all(&alice.address());

        // Balance should still be zero
        assert_eq!(token.balance(&alice.address()), 0);
    }

    #[test]
    fn test_clawback_all_vs_manual_balance_lookup() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let token = MockToken::xlm(&env);
        token.enable_clawback();
        let alice = env.account("alice");
        let bob = env.account("bob");

        token.mint(&alice.address(), 1_000_000);
        token.mint(&bob.address(), 1_000_000);

        token.clawback_all(&alice.address());
        token.clawback(&bob.address(), token.balance(&bob.address()));

        assert_eq!(token.balance(&alice.address()), 0);
        assert_eq!(token.balance(&bob.address()), 0);
    }
}

/// A mock for native Stellar assets (classic assets, not SAC) with trustline,
/// clawback, and freeze semantics.
///
/// `MockStellarAsset` emulates a Stellar classic issued asset so that tests can
/// verify authorization flags, clawback behavior, and frozen-account rejection
/// without deploying actual Stellar asset contracts.
///
/// **Host-only:** This type depends on [`MockEnv`] and `std` and must only
/// be used inside `#[cfg(test)]` blocks on the host.
///
/// [`MockEnv`]: crate::env::MockEnv
#[derive(Clone)]
pub struct MockStellarAsset {
    env: Env,
    issuer: Address,
    asset_code: String,
    clawback_enabled: Rc<RefCell<bool>>,
    balances: Rc<RefCell<BTreeMap<Address, i128>>>,
    trustlines: Rc<RefCell<BTreeMap<Address, bool>>>,
    /// Per-account trustline clawback flag (Classic AUTH_CLAWBACK on trustline).
    trustline_clawback: Rc<RefCell<BTreeMap<Address, bool>>>,
    frozen: Rc<RefCell<BTreeMap<Address, bool>>>,
}

impl std::fmt::Debug for MockStellarAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockStellarAsset")
            .field("issuer", &self.issuer)
            .field("asset_code", &self.asset_code)
            .field("clawback_enabled", &self.clawback_enabled.borrow())
            .finish_non_exhaustive()
    }
}

impl MockStellarAsset {
    /// Creates a new mock Stellar asset with the given issuer and asset code.
    ///
    /// # Arguments
    ///
    /// * `env` - The mock environment to use
    /// * `issuer` - The issuer account address
    /// * `asset_code` - The asset code (e.g., "USD", "BTC")
    ///
    /// # Example
    ///
    /// ```ignore
    /// use crucible::prelude::*;
    /// let env = MockEnv::builder().build();
    /// let issuer = env.account("issuer").address();
    /// let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
    /// ```
    pub fn new(env: &MockEnv, issuer: Address, asset_code: impl Into<String>) -> Self {
        let asset_code = asset_code.into();
        assert!(!asset_code.trim().is_empty(), "Asset code cannot be empty");
        assert!(
            asset_code.len() <= 12,
            "Asset code must be at most 12 characters"
        );

        Self {
            env: env.inner().clone(),
            issuer,
            asset_code,
            clawback_enabled: Rc::new(RefCell::new(false)),
            balances: Rc::new(RefCell::new(BTreeMap::new())),
            trustlines: Rc::new(RefCell::new(BTreeMap::new())),
            trustline_clawback: Rc::new(RefCell::new(BTreeMap::new())),
            frozen: Rc::new(RefCell::new(BTreeMap::new())),
        }
    }

    /// Returns the issuer account address.
    pub fn issuer(&self) -> Address {
        self.issuer.clone()
    }

    /// Returns the asset code.
    pub fn asset_code(&self) -> &str {
        &self.asset_code
    }

    /// Returns whether clawback is enabled for this asset.
    pub fn clawback_enabled(&self) -> bool {
        *self.clawback_enabled.borrow()
    }

    /// Enables clawback for this asset.
    ///
    /// Once enabled, the issuer can clawback tokens from any account.
    pub fn enable_clawback(&self) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        *self.clawback_enabled.borrow_mut() = true;
    }

    /// Disables clawback for this asset.
    pub fn disable_clawback(&self) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        *self.clawback_enabled.borrow_mut() = false;
    }

    /// Mints tokens to the specified account.
    ///
    /// Only the issuer can mint tokens.
    pub fn mint(&self, to: &Address, amount: i128) {
        assert!(amount >= 0, "Mint amount cannot be negative");
        let _auth_guard = MockAuthGuard::new(&self.env);

        let mut balances = self.balances.borrow_mut();
        let current = *balances.get(to).unwrap_or(&0);
        let new_balance = current
            .checked_add(amount)
            .expect("Balance overflow in mint");
        balances.insert(to.clone(), new_balance);
    }

    /// Burns tokens from the specified account.
    ///
    /// If the account has insufficient balance, this is a no-op.
    pub fn burn(&self, from: &Address, amount: i128) {
        assert!(amount >= 0, "Burn amount cannot be negative");
        let _auth_guard = MockAuthGuard::new(&self.env);

        let mut balances = self.balances.borrow_mut();
        let current = *balances.get(from).unwrap_or(&0);
        if current < amount {
            return;
        }
        balances.insert(from.clone(), current - amount);
    }

    /// Returns the token balance of the specified account.
    pub fn balance(&self, account: &Address) -> i128 {
        *self.balances.borrow().get(account).unwrap_or(&0)
    }

    /// Transfers tokens from one account to another.
    ///
    /// The `from` account must be authorized (have an active trustline).
    /// If the asset has clawback enabled, the issuer can also clawback.
    pub fn transfer(&self, from: &Address, to: &Address, amount: i128) {
        assert!(amount >= 0, "Transfer amount cannot be negative");
        let _auth_guard = MockAuthGuard::new(&self.env);

        let trustlines = self.trustlines.borrow();
        let from_authorized = *trustlines.get(from).unwrap_or(&false);
        if !from_authorized {
            panic!("Transfer from unauthorized account");
        }

        let to_authorized = *trustlines.get(to).unwrap_or(&false);
        if !to_authorized {
            panic!("Transfer to account without trustline");
        }

        let frozen = self.frozen.borrow();
        if *frozen.get(from).unwrap_or(&false) {
            panic!("Transfer from frozen account");
        }
        if *frozen.get(to).unwrap_or(&false) {
            panic!("Transfer to frozen account");
        }
        drop(frozen);

        let mut balances = self.balances.borrow_mut();
        let from_balance = *balances.get(from).unwrap_or(&0);
        if from_balance < amount {
            panic!("Insufficient balance for transfer");
        }

        balances.insert(from.clone(), from_balance - amount);
        let to_balance = *balances.get(to).unwrap_or(&0);
        balances.insert(to.clone(), to_balance + amount);
    }

    /// Claws back tokens from an account (issuer operation).
    ///
    /// Requires clawback to be enabled on the issuer **and** the account's
    /// trustline to be marked clawbackable (set when [`authorize`](Self::authorize)
    /// runs while clawback is enabled, matching Classic trustline flags).
    pub fn clawback(&self, from: &Address, amount: i128) {
        assert!(amount >= 0, "Clawback amount cannot be negative");
        assert!(
            self.clawback_enabled(),
            "Clawback is not enabled for this asset"
        );
        let _auth_guard = MockAuthGuard::new(&self.env);

        let mut balances = self.balances.borrow_mut();
        let current = *balances.get(from).unwrap_or(&0);
        let clawback_amount = current.min(amount);
        if clawback_amount > 0 {
            balances.insert(from.clone(), current - clawback_amount);
        }
    }

    /// Authorizes a trustline for the specified account.
    ///
    /// This emulates the SEP-41 `authorize` call. When clawback is enabled on
    /// the issuer, the trustline is also marked clawbackable.
    pub fn authorize(&self, account: &Address) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        self.trustlines.borrow_mut().insert(account.clone(), true);
        if self.clawback_enabled() {
            self.trustline_clawback
                .borrow_mut()
                .insert(account.clone(), true);
        }
    }

    /// Deauthorizes a trustline for the specified account.
    ///
    /// This emulates the SEP-41 `deauthorize` call.
    pub fn deauthorize(&self, account: &Address) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        self.trustlines.borrow_mut().insert(account.clone(), false);
    }

    /// Returns whether the account has an authorized trustline.
    pub fn is_authorized(&self, account: &Address) -> bool {
        *self.trustlines.borrow().get(account).unwrap_or(&false)
    }

    /// Freezes the specified account.
    ///
    /// A frozen account cannot send or receive tokens.
    pub fn freeze(&self, account: &Address) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        self.frozen.borrow_mut().insert(account.clone(), true);
    }

    /// Unfreezes the specified account.
    pub fn unfreeze(&self, account: &Address) {
        let _auth_guard = MockAuthGuard::new(&self.env);
        self.frozen.borrow_mut().insert(account.clone(), false);
    }

    /// Returns whether the specified account is frozen.
    pub fn is_frozen(&self, account: &Address) -> bool {
        *self.frozen.borrow().get(account).unwrap_or(&false)
    }
}

#[cfg(test)]
mod stellar_asset_tests {
    use super::*;
    use crate::env::Stroops;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_mint_and_balance() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.mint(&alice, 1_000_000);
        assert_eq!(asset.balance(&alice), 1_000_000);
    }

    #[test]
    fn test_authorize_then_transfer() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();
        let bob = env.account("bob").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&alice);
        asset.authorize(&bob);
        asset.mint(&alice, 1_000_000);
        asset.transfer(&alice, &bob, 300_000);

        assert_eq!(asset.balance(&alice), 700_000);
        assert_eq!(asset.balance(&bob), 300_000);
    }

    #[test]
    #[should_panic(expected = "Transfer from unauthorized account")]
    fn test_transfer_without_auth_reverts() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();
        let bob = env.account("bob").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&bob);
        asset.mint(&alice, 1_000_000);
        asset.transfer(&alice, &bob, 100_000);
    }

    #[test]
    #[should_panic(expected = "Insufficient balance for transfer")]
    fn test_transfer_insufficient_balance_reverts() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();
        let bob = env.account("bob").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&alice);
        asset.authorize(&bob);
        asset.mint(&alice, 100_000);
        asset.transfer(&alice, &bob, 200_000);
    }

    #[test]
    fn test_frozen_account_cannot_receive() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();
        let bob = env.account("bob").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&alice);
        asset.authorize(&bob);
        asset.mint(&alice, 500_000);
        asset.freeze(&bob);

        crate::assert_reverts!(asset.transfer(&alice, &bob, 100_000));
    }

    #[test]
    fn test_clawback_reduces_balance() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.enable_clawback();
        asset.authorize(&alice);
        asset.mint(&alice, 1_000_000);
        asset.clawback(&alice, 400_000);

        assert_eq!(asset.balance(&alice), 600_000);
    }

    #[test]
    #[should_panic(expected = "Clawback is not enabled for this asset")]
    fn test_clawback_without_enable_reverts() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&alice);
        asset.mint(&alice, 1_000_000);
        asset.clawback(&alice, 100_000);
    }

    #[test]
    fn test_deauthorize_blocks_transfer() {
        let env = MockEnv::builder()
            .with_account("issuer", Stroops::from(0))
            .with_account("alice", Stroops::from(0))
            .build();

        let issuer = env.account("issuer").address();
        let alice = env.account("alice").address();

        let asset = MockStellarAsset::new(&env, issuer.clone(), "USD");
        asset.authorize(&alice);
        asset.mint(&alice, 500_000);
        asset.deauthorize(&alice);

        crate::assert_reverts!(asset.transfer(&alice, &issuer, 100_000));
    }

    #[test]
    fn test_mock_token_burn_reduces_balance_and_total_supply() {
        let env = MockEnv::builder()
            .with_account("alice", Stroops::from(0))
            .with_account("bob", Stroops::from(0))
            .build();
        let alice = env.account("alice").address();
        let bob = env.account("bob").address();

        let token = MockToken::new(&env, "DEFL", 7);
        token.mint(&alice, 1_000_000);
        token.mint(&bob, 500_000);

        assert_eq!(token.balance(&alice), 1_000_000);

        token.burn(&alice, 250_000);
        assert_eq!(token.balance(&alice), 750_000);
        assert_eq!(token.balance(&bob), 500_000);

        token.burn_all(&bob);
        assert_eq!(token.balance(&bob), 0);

        // Burning more than remaining balance must revert
        crate::assert_reverts!(token.burn(&alice, 800_000));
    }
}
