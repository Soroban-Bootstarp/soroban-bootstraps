#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

/// Storage key mapping token ID → owner
#[contracttype]
pub enum DataKey {
    Owner(u64),
}

#[contract]
pub struct NftContract;

#[contractimpl]
impl NftContract {
    /// Mint a new NFT with `token_id` to `to`. Fails if already minted.
    pub fn mint(env: Env, to: Address, token_id: u64) {
        let key = DataKey::Owner(token_id);
        assert!(
            !env.storage().instance().has(&key),
            "token already minted"
        );
        env.storage().instance().set(&key, &to);
    }

    /// Transfer NFT `token_id` from `from` to `to`.
    pub fn transfer(env: Env, from: Address, to: Address, token_id: u64) {
        from.require_auth();
        let key = DataKey::Owner(token_id);
        let owner: Address = env.storage().instance().get(&key).expect("token not found");
        assert!(owner == from, "not the owner");
        env.storage().instance().set(&key, &to);
    }

    /// Return the owner of `token_id`.
    pub fn owner_of(env: Env, token_id: u64) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Owner(token_id))
            .expect("token not found")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn test_mint_and_owner() {
        let env = Env::default();
        let contract_id = env.register_contract(None, NftContract);
        let client = NftContractClient::new(&env, &contract_id);

        let alice = Address::generate(&env);
        client.mint(&alice, &1);
        assert_eq!(client.owner_of(&1), alice);
    }

    #[test]
    fn test_transfer_ownership() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, NftContract);
        let client = NftContractClient::new(&env, &contract_id);

        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        client.mint(&alice, &42);
        client.transfer(&alice, &bob, &42);
        assert_eq!(client.owner_of(&42), bob);
    }
}
