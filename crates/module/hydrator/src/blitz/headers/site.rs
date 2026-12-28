use crate::blitz::UserAgent;

pub(in crate::blitz) fn is_mobile(profile: &UserAgent) -> bool {
    profile.user_agent.contains("Mobile")
        || profile.os_name == "Android"
        || profile.os_name == "iOS"
}
