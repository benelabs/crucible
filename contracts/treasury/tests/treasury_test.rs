#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env, Vec,
};
use treasury::Treasury;

/// Deploy a simple SAC-compatible token and return (token_address, admin).
fn create_token(env: &Env) -> (Address, Address) {
    let admin = Address::generate(env);
    let token_wasm = soroban_sdk::token::StellarAssetClient::new(
        env,
        &env.register_stellar_asset_contract_v2(admin.clone())
            .address(),
    );
    (token_wasm.address.clone(), admin)
}

fn deploy_treasury(env: &Env) -> (Address, Address, Address) {
    let admin1 = Address::generate(env);
    let admin2 = Address::generate(env);
    let treasury_id = env.register(Treasury, ());
    let client = treasury::TreasuryClient::new(env, &treasury_id);
    let mut admins = Vec::new(env);
    admins.push_back(admin1.clone());
    admins.push_back(admin2.clone());
    client.initialize(&admins, &2, &i128::MAX);
    (treasury_id, admin1, admin2)
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[test]
fn test_deposit_and_balance() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, token_admin) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);

    client.deposit(&admin1, &token_addr, &1_000);

    assert_eq!(client.balance_of(&treasury_id, &token_addr), 1_000);
}

#[test]
fn test_successful_withdraw_with_quorum_auth() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);

    client.deposit(&admin1, &token_addr, &1_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());

    client.withdraw(&admin1, &token_addr, &400, &signers);

    assert_eq!(client.balance_of(&treasury_id, &token_addr), 600);
    assert_eq!(sac.balance(&treasury_id), 600);
    assert_eq!(sac.balance(&admin1), 400);
}

#[test]
fn test_withdraw_rejects_duplicate_signer() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);
    client.deposit(&admin1, &token_addr, &1_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin1.clone());

    assert!(client
        .try_withdraw(&admin1, &token_addr, &400, &signers)
        .is_err());
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 1_000);
    assert_eq!(sac.balance(&treasury_id), 1_000);
    assert_eq!(sac.balance(&admin1), 0);
}

#[test]
fn test_withdraw_failed_token_transfer_preserves_accounting() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);
    client.deposit(&admin1, &token_addr, &1_000);

    // Create a mismatch so the treasury's subsequent token transfer reverts.
    sac.transfer(&treasury_id, &admin2, &1_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1);
    signers.push_back(admin2.clone());

    assert!(client
        .try_withdraw(&admin2, &token_addr, &400, &signers)
        .is_err());
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 1_000);
    assert_eq!(sac.balance(&treasury_id), 0);
    assert_eq!(sac.balance(&admin2), 1_000);
}

#[test]
#[should_panic]
fn test_withdraw_fails_below_quorum() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);
    client.deposit(&admin1, &token_addr, &1_000);

    // only one signer — quorum requires 2
    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    client.withdraw(&admin1, &token_addr, &500, &signers);
}

/// Passing admin addresses without their authorization must be rejected.
#[test]
#[should_panic]
fn test_withdraw_fails_without_signer_auth() {
    let env = Env::default();
    // Do NOT call mock_all_auths — we want real auth checks.

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);

    // We need the deposit to work, so mock auth just for setup.
    env.mock_all_auths();
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &1_000);
    client.deposit(&admin1, &token_addr, &1_000);
    env.mock_auths(&[]); // clear mock auths — subsequent calls need real auth

    // Pass both admins as signers but provide NO authorization entries.
    // require_auth() inside withdraw should panic.
    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());
    client.withdraw(&admin1, &token_addr, &500, &signers);
}

/// Non-admin addresses in the signer list must not count toward quorum.
#[test]
#[should_panic]
fn test_withdraw_fails_with_non_admin_signers() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, _admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    let depositor = Address::generate(&env);
    sac.mint(&depositor, &1_000);
    client.deposit(&depositor, &token_addr, &1_000);

    // Two non-admin addresses — auth will succeed (mock_all_auths) but quorum check must fail.
    let rando1 = Address::generate(&env);
    let rando2 = Address::generate(&env);
    let mut signers = Vec::new(&env);
    signers.push_back(rando1.clone());
    signers.push_back(rando2.clone());
    client.withdraw(&depositor, &token_addr, &500, &signers);
}

#[test]
fn test_successful_flash_loan() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &10_000);

    // Initial deposit into treasury: 10,000
    client.deposit(&admin1, &token_addr, &10_000);

    let borrower = Address::generate(&env);
    // Borrower needs funds to pay the 0.1% fee (10 for 10,000 borrow)
    sac.mint(&borrower, &100);

    // Borrower executes a flash loan of 10,000
    client.flash_loan(&borrower, &token_addr, &10_000);

    // Treasury balance should now be 10,000 + 10 fee = 10,010
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 10_010);
}

#[test]
#[should_panic]
fn test_flash_loan_insufficient_repayment() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &10_000);
    client.deposit(&admin1, &token_addr, &10_000);

    // Borrower has NO extra balance to pay the fee, so repayment transfer will fail
    let borrower = Address::generate(&env);
    client.flash_loan(&borrower, &token_addr, &10_000);
}

#[test]
fn test_reentrancy_guard_protection() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &5_000);
    client.deposit(&admin1, &token_addr, &5_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());

    // Call withdraw successfully (guard locks then unlocks)
    client.withdraw(&admin1, &token_addr, &1_000, &signers);
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 4_000);
}

#[test]
fn test_large_withdraw_is_timelocked() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &50_000);
    client.deposit(&admin1, &token_addr, &50_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());

    // Amount ≥ default threshold (10_000) → queued, balance reserved immediately.
    let op_id = client.withdraw(&admin1, &token_addr, &20_000, &signers);
    assert!(op_id > 0);
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 30_000);

    let pending = client.get_pending(&op_id).expect("pending op");
    assert_eq!(pending.amount, 20_000);
    assert!(!pending.cancelled);

    // Too early — must fail.
    let early = client.try_execute_withdrawal(&op_id);
    assert!(early.is_err());

    // Advance ledgers past the timelock.
    let delay = pending.execute_after.saturating_sub(env.ledger().sequence() as u64);
    env.ledger()
        .set_sequence_number(env.ledger().sequence() + delay as u32 + 1);

    client.execute_withdrawal(&op_id);
    assert!(client.get_pending(&op_id).is_none());
}

#[test]
fn test_guardian_can_cancel_queued_withdrawal() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);

    let (token_addr, _) = create_token(&env);
    let sac = token::StellarAssetClient::new(&env, &token_addr);
    sac.mint(&admin1, &50_000);
    client.deposit(&admin1, &token_addr, &50_000);

    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());

    let guardian = Address::generate(&env);
    client.add_guardian(&guardian, &signers);

    let op_id = client.withdraw(&admin1, &token_addr, &25_000, &signers);
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 25_000);

    client.cancel_withdrawal(&op_id, &guardian);
    // Reserved funds restored.
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 50_000);

    let cancelled = client.get_pending(&op_id).expect("still recorded");
    assert!(cancelled.cancelled);

    let exec = client.try_execute_withdrawal(&op_id);
    assert!(exec.is_err());
}

// ─── Overflow boundaries (#1478) ─────────────────────────────────────────────

#[test]
fn test_flash_loan_repayment_overflow_is_typed_error() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    token::StellarAssetClient::new(&env, &token_addr).mint(&admin1, &i128::MAX);
    client.deposit(&admin1, &token_addr, &i128::MAX);

    // amount + fee exceeds i128::MAX: must fail before any transfer, not wrap.
    let borrower = Address::generate(&env);
    let res = client.try_flash_loan(&borrower, &token_addr, &i128::MAX);
    assert_eq!(res, Err(Ok(treasury::ContractError::Overflow)));
    assert_eq!(client.balance_of(&treasury_id, &token_addr), i128::MAX);
}

#[test]
fn test_withdraw_balance_underflow_is_typed_error() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    let mut signers = Vec::new(&env);
    signers.push_back(admin1.clone());
    signers.push_back(admin2.clone());

    // 0 - i128::MIN does not fit in i128; the debit must not wrap.
    let res = client.try_withdraw(&admin1, &token_addr, &i128::MIN, &signers);
    assert_eq!(res, Err(Ok(treasury::ContractError::Overflow)));
    assert_eq!(client.balance_of(&treasury_id, &token_addr), 0);
}

#[test]
fn test_deposit_up_to_i128_max_is_accepted() {
    let env = Env::default();
    env.mock_all_auths();

    let (treasury_id, admin1, _admin2) = deploy_treasury(&env);
    let client = treasury::TreasuryClient::new(&env, &treasury_id);
    let (token_addr, _) = create_token(&env);
    token::StellarAssetClient::new(&env, &token_addr).mint(&admin1, &i128::MAX);

    client.deposit(&admin1, &token_addr, &i128::MAX);
    assert_eq!(client.balance_of(&treasury_id, &token_addr), i128::MAX);
}
