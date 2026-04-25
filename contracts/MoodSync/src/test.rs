#[cfg(test)]
mod tests {
    use soroban_sdk::{Env, Address, Symbol};
    use crate::MoodSync;

    #[test]
    fn test_happy_path() {
        let env = Env::default();
        let user = Address::random(&env);

        for _ in 0..5 {
            MoodSync::log_mood(env.clone(), user.clone(), Symbol::short("happy"), 3);
        }

        let reward = MoodSync::claim_reward(env.clone(), user.clone());
        assert_eq!(reward, 2);
    }

    #[test]
    #[should_panic]
    fn test_no_rewards() {
        let env = Env::default();
        let user = Address::random(&env);

        MoodSync::claim_reward(env, user);
    }

    #[test]
    fn test_state_verification() {
        let env = Env::default();
        let user = Address::random(&env);

        MoodSync::log_mood(env.clone(), user.clone(), Symbol::short("sad"), 3);
        let logs = MoodSync::get_logs(env, user);

        assert_eq!(logs.len(), 1);
    }

    #[test]
    fn test_multiple_rewards() {
        let env = Env::default();
        let user = Address::random(&env);

        for _ in 0..10 {
            MoodSync::log_mood(env.clone(), user.clone(), Symbol::short("ok"), 3);
        }

        let reward = MoodSync::claim_reward(env.clone(), user.clone());
        assert_eq!(reward, 4);
    }

    #[test]
    fn test_log_values() {
        let env = Env::default();
        let user = Address::random(&env);

        MoodSync::log_mood(env.clone(), user.clone(), Symbol::short("focus"), 3);
        let logs = MoodSync::get_logs(env, user);

        assert_eq!(logs.get(0).unwrap().1, 3);
    }
}