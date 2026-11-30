use anyhow::Result;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::registry::version_managers;

pub struct VersionManager {
    pub(in crate::variant) config_files: &'static [&'static str],
    pub cmd: &'static str,
    pub check_args: &'static [&'static str],
    pub update_args: Option<&'static [&'static str]>,
    pub parse: fn(&str) -> Result<Option<VersionManagerIssue>>,
}

#[derive(Debug, PartialEq)]
pub struct VersionManagerIssue {
    pub message: String,
}

static CONFIG_FILES: LazyLock<HashMap<&'static str, &'static VersionManager>> =
    LazyLock::new(|| {
        version_managers()
            .iter()
            .copied()
            .flat_map(|version_manager| {
                version_manager
                    .config_files
                    .iter()
                    .map(move |config_file| (*config_file, version_manager))
            })
            .collect()
    });

pub fn get_version_manager_config(file_name: &str) -> Option<&'static VersionManager> {
    CONFIG_FILES.get(file_name).copied()
}
