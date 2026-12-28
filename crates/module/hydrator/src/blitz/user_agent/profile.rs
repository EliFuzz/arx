use crate::blitz::UserAgent;
use crate::blitz::user_agent::random_default;
use rand::random_range;

pub(in crate::blitz) fn resolve_profile(user_agents: &[UserAgent]) -> UserAgent {
    match user_agents {
        [] => random_default(),
        many => many[random_range(0..many.len())].clone(),
    }
}
