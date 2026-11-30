mod permissions_config;
pub mod permissions_validator;

pub use permissions_validator::{init_permission_config, is_command_allowed};
