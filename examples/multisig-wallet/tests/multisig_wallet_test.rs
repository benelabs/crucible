use crucible::prelude::*;
use crucible::token::MockToken;
use crucible_example_multisig_wallet::{MultisigWallet, MultisigWalletClient};
use soroban_sdk::vec;

#[test]
fn multisig_wallet_enforces_threshold_and_executes_transfer() {
    let env = MockEnv::builder()
        .with_account("alice", Stroops::xlm(100))
        .with_account("bob", Stroops::xlm(100))
        .with_account("carol", Stroops::xlm(100))
        .with_account("recipient", Stroops::xlm(10))
        .with_contract::<MultisigWallet>()
        .build();

    let alice = env.account("alice").address();
    let bob = env.account("bob").address();
    let carol = env.account("carol").address();
    let recipient = env.account("recipient").address();

    let token = MockToken::new(&env, "MSW", 7);
    token.mint(&alice, 1_000);

    let wallet_id = env.contract_id::<MultisigWallet>();
    let client = MultisigWalletClient::new(env.inner(), &wallet_id);

    let owners = vec![env.inner(), alice.clone(), bob.clone(), carol.clone()];
    client.initialize(&owners, &2);
    client.deposit(&alice, &token.address(), &500);

    let tx_id = client.submit_tx(&alice, &token.address(), &recipient, &200);
    assert_eq!(client.get_tx(&tx_id).approvals.len(), 1);

    // Executing with only 1 of 2 required approvals must fail.
    assert!(client.try_execute_tx(&alice, &tx_id).is_err());

    // Bob approves and then revokes; execution still fails.
    client.approve_tx(&bob, &tx_id);
    assert_eq!(client.get_tx(&tx_id).approvals.len(), 2);
    client.revoke_tx(&bob, &tx_id);
    assert_eq!(client.get_tx(&tx_id).approvals.len(), 1);
    assert!(client.try_execute_tx(&alice, &tx_id).is_err());

    // Carol approves -> threshold (2) met -> execution transfers 200 tokens.
    client.approve_tx(&carol, &tx_id);
    client.execute_tx(&carol, &tx_id);

    assert!(client.get_tx(&tx_id).executed);
    assert_eq!(token.balance(&recipient), 200);
    assert_eq!(token.balance(&wallet_id), 300);
}
