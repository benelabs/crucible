use crucible::prelude::*;
use crucible_example_event_indexed_query::{
    EventIndexedRegistry, EventIndexedRegistryClient, OrderPayload,
};
use soroban_sdk::symbol_short;

#[test]
fn event_indexed_query_filters_and_parses_structured_topics() {
    let env = MockEnv::builder()
        .with_account("alice", Stroops::xlm(100))
        .with_account("bob", Stroops::xlm(100))
        .with_contract::<EventIndexedRegistry>()
        .build();

    let alice = env.account("alice").address();
    let bob = env.account("bob").address();
    let contract_id = env.contract_id::<EventIndexedRegistry>();
    let client = EventIndexedRegistryClient::new(env.inner(), &contract_id);

    // 1. Create order -> query by wildcard and decode typed payload.
    client.create_order(&alice, &1, &500);
    let created = env.events_parsed((
        symbol_short!("order"),
        symbol_short!("created"),
        symbol_short!("_"),
        symbol_short!("_"),
    ));
    assert_eq!(created.len(), 1);
    let payload: OrderPayload = created[0].data_as();
    assert_eq!(payload.amount, 500);

    // 2. Settle order -> query with wildcard action topic.
    env.advance_time(Duration::seconds(10));
    client.settle_order(&alice, &1, &500);
    let settled = env.events_matching((
        symbol_short!("order"),
        symbol_short!("_"),
        alice.clone(),
        symbol_short!("_"),
    ));
    settled.assert_count(1);
    assert_eq!(settled.topic_as::<soroban_sdk::Symbol>(0, 1), symbol_short!("settled"));

    // 3. Second order from Bob -> verify owner topic filtering.
    client.create_order(&bob, &2, &900);
    let bob_orders = env.events_parsed((
        symbol_short!("order"),
        symbol_short!("created"),
        bob,
        symbol_short!("_"),
    ));
    assert_eq!(bob_orders.len(), 1);
    assert_eq!(bob_orders[0].data_as::<OrderPayload>().amount, 900);

    // 4. Audit event -> query by category and actor.
    client.record_audit(&alice, &symbol_short!("kyc"), &200);
    let audits = env.events_matching((symbol_short!("audit"), symbol_short!("kyc"), alice));
    audits.assert_count(1);
    assert_eq!(audits.data_as::<u32>(0), 200);
}
