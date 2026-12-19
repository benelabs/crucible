#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env, Vec,
};

/// A pending token transfer transaction requiring M-of-N owner approvals.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WalletTx {
    pub proposer: Address,
    pub token: Address,
    pub recipient: Address,
    pub amount: i128,
    pub approvals: Vec<Address>,
    pub executed: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Owners,
    Threshold,
    NextTxId,
    Tx(u64),
}

/// Multi-signature wallet contract with threshold-based transaction approval.
#[contract]
#[derive(Default)]
pub struct MultisigWallet;

#[contractimpl]
impl MultisigWallet {
    /// Initializes the wallet with a list of unique `owners` and approval `threshold`.
    pub fn initialize(env: Env, owners: Vec<Address>, threshold: u32) {
        if env.storage().instance().has(&DataKey::Owners) {
            panic!("already initialized");
        }
        if owners.is_empty() || threshold == 0 || threshold > owners.len() {
            panic!("invalid owners or threshold");
        }
        env.storage().instance().set(&DataKey::Owners, &owners);
        env.storage().instance().set(&DataKey::Threshold, &threshold);
        env.storage().instance().set(&DataKey::NextTxId, &0u64);
    }

    /// Deposits `amount` of `token` from `from` into the wallet.
    pub fn deposit(env: Env, from: Address, token: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        token::Client::new(&env, &token).transfer(&from, &env.current_contract_address(), &amount);
    }

    /// Submits a new transfer transaction, automatically recording the proposer's approval.
    pub fn submit_tx(
        env: Env,
        proposer: Address,
        token: Address,
        recipient: Address,
        amount: i128,
    ) -> u64 {
        proposer.require_auth();
        Self::require_owner(&env, &proposer);
        if amount <= 0 {
            panic!("amount must be positive");
        }

        let tx_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextTxId)
            .unwrap_or(0);
        env.storage().instance().set(&DataKey::NextTxId, &(tx_id + 1));

        let mut approvals = Vec::new(&env);
        approvals.push_back(proposer.clone());

        let tx = WalletTx {
            proposer: proposer.clone(),
            token,
            recipient,
            amount,
            approvals,
            executed: false,
        };
        env.storage().persistent().set(&DataKey::Tx(tx_id), &tx);
        env.events().publish((symbol_short!("submit"), tx_id), proposer);
        tx_id
    }

    /// Approves a pending transaction as an owner.
    pub fn approve_tx(env: Env, owner: Address, tx_id: u64) {
        owner.require_auth();
        Self::require_owner(&env, &owner);

        let mut tx = Self::get_tx(env.clone(), tx_id);
        if tx.executed {
            panic!("transaction already executed");
        }
        if tx.approvals.iter().any(|a| a == owner) {
            panic!("already approved by owner");
        }

        tx.approvals.push_back(owner.clone());
        env.storage().persistent().set(&DataKey::Tx(tx_id), &tx);
        env.events().publish((symbol_short!("approve"), tx_id), owner);
    }

    /// Revokes a previous approval from a pending transaction.
    pub fn revoke_tx(env: Env, owner: Address, tx_id: u64) {
        owner.require_auth();
        Self::require_owner(&env, &owner);

        let mut tx = Self::get_tx(env.clone(), tx_id);
        if tx.executed {
            panic!("transaction already executed");
        }

        let mut updated = Vec::new(&env);
        let mut removed = false;
        for a in tx.approvals.iter() {
            if a == owner {
                removed = true;
            } else {
                updated.push_back(a);
            }
        }
        if !removed {
            panic!("approval not found");
        }

        tx.approvals = updated;
        env.storage().persistent().set(&DataKey::Tx(tx_id), &tx);
        env.events().publish((symbol_short!("revoke"), tx_id), owner);
    }

    /// Executes a transaction once it has reached the configured approval threshold.
    pub fn execute_tx(env: Env, executor: Address, tx_id: u64) {
        executor.require_auth();
        Self::require_owner(&env, &executor);

        let mut tx = Self::get_tx(env.clone(), tx_id);
        if tx.executed {
            panic!("transaction already executed");
        }

        let threshold: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Threshold)
            .expect("not initialized");
        if tx.approvals.len() < threshold {
            panic!("insufficient approvals");
        }

        tx.executed = true;
        env.storage().persistent().set(&DataKey::Tx(tx_id), &tx);

        token::Client::new(&env, &tx.token).transfer(
            &env.current_contract_address(),
            &tx.recipient,
            &tx.amount,
        );
        env.events()
            .publish((symbol_short!("execute"), tx_id), tx.amount);
    }

    /// Returns the transaction details for `tx_id`.
    pub fn get_tx(env: Env, tx_id: u64) -> WalletTx {
        env.storage()
            .persistent()
            .get(&DataKey::Tx(tx_id))
            .expect("transaction not found")
    }

    fn require_owner(env: &Env, caller: &Address) {
        let owners: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::Owners)
            .expect("not initialized");
        if !owners.iter().any(|o| o == *caller) {
            panic!("caller is not an owner");
        }
    }
}
