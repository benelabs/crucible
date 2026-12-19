use crucible::prelude::*;
use crucible::token::MockToken;
use crucible_example_rate_limited_faucet::{RateLimitedFaucet, RateLimitedFaucetClient};

#[test]
fn rate_limited_faucet_enforces_per_address_window_and_resets_after_cooldown() {
    let env = MockEnv::builder()
        .with_account("funder", Stroops::xlm(100))
        .with_account("alice", Stroops::xlm(10))
        .with_account("bob", Stroops::xlm(10))
        .with_contract::<RateLimitedFaucet>()
        .build();

    let funder = env.account("funder").address();
    let alice = env.account("alice").address();
    let bob = env.account("bob").address();

    let token = MockToken::new(&env, "FAU", 7);
    let faucet_id = env.contract_id::<RateLimitedFaucet>();
    token.mint(&faucet_id, 10_000);
    let _ = funder;

    let client = RateLimitedFaucetClient::new(env.inner(), &faucet_id);
    client.initialize(&token.address(), &100, &3600);

    assert_eq!(client.remaining_allowance(&alice), 100);
    client.claim(&alice, &60);
    assert_eq!(client.remaining_allowance(&alice), 40);
    assert_eq!(token.balance(&alice), 60);

    // Exceeding the 100-token window cap for Alice must revert.
    assert!(client.try_claim(&alice, &50).is_err());

    // Bob has an independent per-address allowance in the same window.
    client.claim(&bob, &100);
    assert_eq!(token.balance(&bob), 100);
    assert_eq!(client.remaining_allowance(&bob), 0);

    // Advancing past the 3600s window resets Alice's allowance.
    env.advance_time(Duration::seconds(3600));
    assert_eq!(client.remaining_allowance(&alice), 100);
    client.claim(&alice, &100);
    assert_eq!(token.balance(&alice), 160);
}
