#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

/// Keys for proposal data
#[contracttype]
pub enum DataKey {
    Title(u32),
    YesVotes(u32),
    NoVotes(u32),
    ProposalCount,
}

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {
    /// Create a new proposal with the given title. Returns the proposal ID.
    pub fn create_proposal(env: Env, title: String) -> u32 {
        let id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0);

        env.storage().instance().set(&DataKey::Title(id), &title);
        env.storage().instance().set(&DataKey::YesVotes(id), &0u32);
        env.storage().instance().set(&DataKey::NoVotes(id), &0u32);
        env.storage()
            .instance()
            .set(&DataKey::ProposalCount, &(id + 1));
        id
    }

    /// Cast a vote on proposal `id`. `approve = true` for yes, `false` for no.
    pub fn vote(env: Env, voter: Address, proposal_id: u32, approve: bool) {
        voter.require_auth();
        if approve {
            let yes: u32 = env
                .storage()
                .instance()
                .get(&DataKey::YesVotes(proposal_id))
                .unwrap_or(0);
            env.storage()
                .instance()
                .set(&DataKey::YesVotes(proposal_id), &(yes + 1));
        } else {
            let no: u32 = env
                .storage()
                .instance()
                .get(&DataKey::NoVotes(proposal_id))
                .unwrap_or(0);
            env.storage()
                .instance()
                .set(&DataKey::NoVotes(proposal_id), &(no + 1));
        }
    }

    /// Return (yes_votes, no_votes) for a proposal.
    pub fn get_votes(env: Env, proposal_id: u32) -> (u32, u32) {
        let yes = env
            .storage()
            .instance()
            .get(&DataKey::YesVotes(proposal_id))
            .unwrap_or(0);
        let no = env
            .storage()
            .instance()
            .get(&DataKey::NoVotes(proposal_id))
            .unwrap_or(0);
        (yes, no)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Env, String};

    #[test]
    fn test_create_proposal() {
        let env = Env::default();
        let contract_id = env.register_contract(None, VotingContract);
        let client = VotingContractClient::new(&env, &contract_id);

        let id = client.create_proposal(&String::from_str(&env, "Fund the project"));
        assert_eq!(id, 0);
    }

    #[test]
    fn test_vote_and_count() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, VotingContract);
        let client = VotingContractClient::new(&env, &contract_id);

        let id = client.create_proposal(&String::from_str(&env, "Upgrade protocol"));

        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        client.vote(&alice, &id, &true);
        client.vote(&bob, &id, &false);

        let (yes, no) = client.get_votes(&id);
        assert_eq!(yes, 1);
        assert_eq!(no, 1);
    }
}
