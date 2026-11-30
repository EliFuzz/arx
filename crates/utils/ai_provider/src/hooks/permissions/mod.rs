mod permissions_config;
mod permissions_validator;

pub use crate::hooks::permissions::permissions_validator::{
    init_permission_config, is_command_allowed,
};
