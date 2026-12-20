use crucible::prelude::*;
use crucible_example_upgradeable_contract::{
    UpgradeError, UpgradeableContract, UpgradeableContractClient, V2State,
};

#[test]
fn storage_migration_preserves_v1_state_and_enforces_admin_only() {
    let env = MockEnv::builder()
        .with_account("admin", Stroops::xlm(100))
        .with_account("outsider", Stroops::xlm(100))
        .with_contract::<UpgradeableContract>()
        .build();

    let admin = env.account("admin").address();
    let outsider = env.account("outsider").address();
    let contract_id = env.contract_id::<UpgradeableContract>();
    let client = UpgradeableContractClient::new(env.inner(), &contract_id);
    env.inner().mock_all_auths();

    client.initialize(&admin);
    assert_eq!(client.schema_version(), 1);
    assert_eq!(client.increment(&42), 42);

    // Non-admin cannot migrate storage
    assert_eq!(
        client.try_migrate_v1_to_v2(&outsider, &2026),
        Err(Ok(UpgradeError::Unauthorized))
    );

    // Admin migrates v1 -> v2, preserving counter and owner
    let migrated: V2State = client.migrate_v1_to_v2(&admin, &2026);
    assert_eq!(
        migrated,
        V2State {
            counter: 42,
            owner: admin.clone(),
            migration_note_code: 2026,
        }
    );
    assert_eq!(client.schema_version(), 2);

    // Re-running v1 -> v2 migration fails cleanly
    assert_eq!(
        client.try_migrate_v1_to_v2(&admin, &9999),
        Err(Ok(UpgradeError::InvalidVersion))
    );

    // Counter continues working on V2 schema
    assert_eq!(client.increment(&8), 50);
    assert_eq!(client.v2_state().unwrap().counter, 50);
}
