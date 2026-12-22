#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, BytesN, Env, Val,
    Vec,
};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Deployed(BytesN<32>),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FactoryError {
    AlreadyDeployed = 1,
}

#[contract]
#[derive(Default)]
pub struct ContractFactory;

#[contractimpl]
impl ContractFactory {
    /// Predicts the deterministic Soroban contract address derived from this
    /// factory's address and `salt` (CREATE2-style derivation).
    pub fn predict_address(env: Env, salt: BytesN<32>) -> Address {
        env.deployer()
            .with_current_contract(salt)
            .deployed_address()
    }

    /// Deterministically deploys a child contract using `wasm_hash` and `salt`,
    /// rejecting duplicate deployments for the same `salt`.
    pub fn deploy(
        env: Env,
        deployer: Address,
        wasm_hash: BytesN<32>,
        salt: BytesN<32>,
        constructor_args: Vec<Val>,
    ) -> Result<Address, FactoryError> {
        deployer.require_auth();
        if env.storage().persistent().has(&DataKey::Deployed(salt.clone())) {
            return Err(FactoryError::AlreadyDeployed);
        }

        let deployed_addr = env
            .deployer()
            .with_current_contract(salt.clone())
            .deploy_v2(wasm_hash, constructor_args);

        env.storage()
            .persistent()
            .set(&DataKey::Deployed(salt.clone()), &deployed_addr);
        env.events()
            .publish((symbol_short!("deployed"), salt), deployed_addr.clone());
        Ok(deployed_addr)
    }

    /// Returns the recorded address for `salt`, if previously deployed by this factory.
    pub fn get_deployed(env: Env, salt: BytesN<32>) -> Option<Address> {
        env.storage().persistent().get(&DataKey::Deployed(salt))
    }
}
