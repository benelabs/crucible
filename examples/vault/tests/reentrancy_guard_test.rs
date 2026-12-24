use crucible::prelude::*;
use crucible::token::MockToken;
use example_vault::{Vault, VaultClient};

#[test]
fn vault_reentrancy_guard_blocks_nested_entry_and_releases_after_withdraw() {
    let env = MockEnv::builder()
        .with_account("alice", Stroops::xlm(100))
        .with_contract::<Vault>()
        .build();

    let alice = env.account("alice").address();
    let token = MockToken::new(&env, "VLT", 7);
    token.mint(&alice, 1_000);

    let vault_id = env.contract_id::<Vault>();
    let client = VaultClient::new(env.inner(), &vault_id);

    let unlock_time = env.timestamp() + 100;
    let dep_id = client.deposit(&alice, &token.address(), &500, &unlock_time);

    env.advance_time(Duration::seconds(100));

    // Normal withdraw acquires and releases the lock cleanly.
    assert!(!client.is_locked());
    client.withdraw(&dep_id);
    assert!(!client.is_locked());
    assert_eq!(token.balance(&alice), 1_000);

    // Simulate an in-flight call holding the reentrancy lock; re-entering must revert.
    let dep_id2 = client.deposit(&alice, &token.address(), &200, &(env.timestamp() + 50));
    env.advance_time(Duration::seconds(50));

    env.inner().as_contract(&vault_id, || {
        Vault::acquire_reentrancy_lock(env.inner());
    });
    assert!(client.is_locked());
    assert!(client.try_withdraw(&dep_id2).is_err());

    // Releasing the lock restores normal execution.
    env.inner().as_contract(&vault_id, || {
        Vault::release_reentrancy_lock(env.inner());
    });
    assert!(!client.is_locked());
    client.withdraw(&dep_id2);
    assert_eq!(token.balance(&alice), 1_000);
}
