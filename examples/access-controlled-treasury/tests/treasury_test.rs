use crucible::prelude::*;
use crucible::token::MockToken;
use crucible_example_access_controlled_treasury::{
    AccessControlledTreasury, AccessControlledTreasuryClient, AuditSummary, Role, TreasuryError,
};

#[test]
fn role_based_access_control_enforces_admin_operator_and_auditor_permissions() {
    let env = MockEnv::builder()
        .with_account("admin", Stroops::xlm(100))
        .with_account("operator", Stroops::xlm(100))
        .with_account("auditor", Stroops::xlm(100))
        .with_account("outsider", Stroops::xlm(100))
        .with_contract::<AccessControlledTreasury>()
        .build();

    let admin = env.account("admin").address();
    let operator = env.account("operator").address();
    let auditor = env.account("auditor").address();
    let outsider = env.account("outsider").address();

    let token = MockToken::new(&env, "USDC", 7);
    token.mint(&admin, 10_000);

    let treasury_id = env.contract_id::<AccessControlledTreasury>();
    let client = AccessControlledTreasuryClient::new(env.inner(), &treasury_id);
    env.inner().mock_all_auths();

    client.initialize(&admin, &token.address());
    assert_eq!(client.role_of(&admin), Some(Role::Admin));

    // Admin grants Operator and Auditor roles
    client.grant_role(&admin, &operator, &Role::Operator);
    client.grant_role(&admin, &auditor, &Role::Auditor);
    assert_eq!(client.role_of(&operator), Some(Role::Operator));
    assert_eq!(client.role_of(&auditor), Some(Role::Auditor));

    // Non-admin cannot grant roles
    assert_eq!(
        client.try_grant_role(&operator, &outsider, &Role::Operator),
        Err(Ok(TreasuryError::Unauthorized))
    );

    // Deposit into treasury
    client.deposit(&admin, &5_000);
    assert_eq!(token.balance(&treasury_id), 5_000);

    // Operator can withdraw; Auditor and Outsider cannot withdraw
    client.withdraw(&operator, &outsider, &1_500);
    assert_eq!(token.balance(&outsider), 1_500);
    assert_eq!(token.balance(&treasury_id), 3_500);

    assert_eq!(
        client.try_withdraw(&auditor, &outsider, &100),
        Err(Ok(TreasuryError::Unauthorized))
    );
    assert_eq!(
        client.try_withdraw(&outsider, &outsider, &100),
        Err(Ok(TreasuryError::Unauthorized))
    );

    // Auditor can inspect audit summary; Operator cannot
    let summary: AuditSummary = client.audit_summary(&auditor);
    assert_eq!(
        summary,
        AuditSummary {
            balance: 3_500,
            total_deposited: 5_000,
            total_withdrawn: 1_500,
            paused: false,
        }
    );
    assert_eq!(
        client.try_audit_summary(&operator),
        Err(Ok(TreasuryError::Unauthorized))
    );

    // Admin pauses withdrawals and revokes operator role
    client.set_paused(&admin, &true);
    assert_eq!(
        client.try_withdraw(&admin, &outsider, &100),
        Err(Ok(TreasuryError::Paused))
    );
    client.revoke_role(&admin, &operator);
    assert_eq!(client.role_of(&operator), None);
}
