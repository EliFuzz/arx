mod version_manager;

#[cfg(feature = "module-version-manager-go")]
pub mod go;
#[cfg(feature = "module-version-manager-jvm")]
pub mod jvm;
#[cfg(feature = "module-version-manager-node")]
pub mod node;
#[cfg(feature = "module-version-manager-python")]
pub mod python;
#[cfg(feature = "module-version-manager-rust")]
pub mod rust;

pub use version_manager::{VersionManager, VersionManagerIssue, get_version_manager_config};
