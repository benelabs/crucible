use crucible::prelude::*;
use crucible_macros::Fixture;

#[derive(Fixture)]
struct BadFixture {
    env: MockEnv,
    #[contract_client(contract = 123)]
    client: (),
}

fn main() {}
