use crucible::prelude::*;
use crucible_macros::Fixture;

#[derive(Fixture)]
struct BadFixture {
    env: MockEnv,
    #[contract_client]
    client: (),
}

fn main() {}
