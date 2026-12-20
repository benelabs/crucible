use crucible::prelude::*;
use crucible_example_storage_rent_optimization::{RentOptimizedStore, RentOptimizedStoreClient};

#[test]
fn storage_rent_optimization_packs_persistent_state_and_separates_temp_nonces() {
    let env = MockEnv::builder()
        .with_account("alice", Stroops::xlm(100))
        .with_contract::<RentOptimizedStore>()
        .build();

    let alice = env.account("alice").address();
    let contract_id = env.contract_id::<RentOptimizedStore>();
    let client = RentOptimizedStoreClient::new(env.inner(), &contract_id);

    let first = client.upsert_account(&alice, &250, &false);
    assert_eq!(first.balance, 250);
    assert!(!first.frozen);

    env.advance_time(Duration::seconds(120));

    let second = client.upsert_account(&alice, &100, &true);
    assert_eq!(second.balance, 350);
    assert!(second.frozen);
    assert!(second.last_updated > first.last_updated);

    let fetched = client.get_account(&alice).expect("account should exist");
    assert_eq!(fetched, second);

    client.set_temp_nonce(&alice, &42);
    assert_eq!(client.get_temp_nonce(&alice), Some(42));
}
