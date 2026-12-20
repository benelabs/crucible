use crucible::prelude::*;
use crucible_example_contract_factory::{ContractFactory, ContractFactoryClient};
use soroban_sdk::BytesN;

#[test]
fn factory_predicts_deterministic_unique_addresses_per_salt() {
    let env = MockEnv::builder()
        .with_contract::<ContractFactory>()
        .build();

    let factory_id = env.contract_id::<ContractFactory>();
    let client = ContractFactoryClient::new(env.inner(), &factory_id);

    let salt_a = BytesN::from_array(env.inner(), &[1u8; 32]);
    let salt_b = BytesN::from_array(env.inner(), &[2u8; 32]);

    let addr_a1 = client.predict_address(&salt_a);
    let addr_a2 = client.predict_address(&salt_a);
    let addr_b = client.predict_address(&salt_b);

    // Same salt always yields the exact same address; distinct salts yield distinct addresses.
    assert_eq!(addr_a1, addr_a2);
    assert_ne!(addr_a1, addr_b);
    assert_ne!(addr_a1, factory_id);
    assert_eq!(client.get_deployed(&salt_a), None);
}
