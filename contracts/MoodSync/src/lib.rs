#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype,
    Env, Address, Symbol, Vec,
};

#[contract]
pub struct MoodSync;

// ✅ FIX: Add #[contracttype]
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Logs(Address),
    Rewards(Address),
}

#[contractimpl]
impl MoodSync {

    // Log mood + payment
    pub fn log_mood(env: Env, user: Address, mood: Symbol, amount: i128) {
        user.require_auth();

        let key = DataKey::Logs(user.clone());

        let mut logs: Vec<(Symbol, i128)> =
            env.storage().instance().get(&key)
            .unwrap_or(Vec::new(&env));

        logs.push_back((mood, amount));

        env.storage().instance().set(&key, &logs);

        // Reward every 5 logs
        if logs.len() % 5 == 0 {
            let reward_key = DataKey::Rewards(user.clone());

            let reward: i128 = env.storage().instance()
                .get(&reward_key)
                .unwrap_or(0);

            env.storage().instance().set(&reward_key, &(reward + 2));
        }
    }

    // Claim reward
    pub fn claim_reward(env: Env, user: Address) -> i128 {
        user.require_auth();

        let key = DataKey::Rewards(user.clone());

        let reward: i128 = env.storage().instance()
            .get(&key)
            .unwrap_or(0);

        if reward == 0 {
            panic!("No rewards available");
        }

        env.storage().instance().set(&key, &0);

        reward
    }

    // View logs
    pub fn get_logs(env: Env, user: Address) -> Vec<(Symbol, i128)> {
        env.storage().instance()
            .get(&DataKey::Logs(user))
            .unwrap_or(Vec::new(&env))
    }
}