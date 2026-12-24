use crucible::prelude::*;
use crucible_macros::Fixture;

#[derive(Fixture)]
struct BadFixture {
    env: MockEnv,
    #[contract_client(contract = Contract, unexpected)]
    client: (),
}

fn main() {}
