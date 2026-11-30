use crate::variant::{VersionManager, VersionManagerIssue};
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Deserializer;

pub const VERSION_MANAGER_RUST: VersionManager = VersionManager {
    config_files: &["Cargo.toml"],
    cmd: "cargo",
    check_args: &["outdated", "--root-deps-only", "--format", "json"],
    update_args: Some(&["update", "--quiet"]),
    parse: parse_rust,
};

#[derive(Deserialize)]
pub(in crate::variant::rust) struct CargoOutdatedCrate {
    pub(in crate::variant::rust) dependencies: Vec<CargoOutdatedDependency>,
}

#[derive(Deserialize)]
pub(in crate::variant::rust) struct CargoOutdatedDependency {
    pub(in crate::variant::rust) name: String,
    pub(in crate::variant::rust) latest: String,
}

fn parse_rust(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let mut messages = Vec::new();
    for outdated_crate in Deserializer::from_str(stdout).into_iter::<CargoOutdatedCrate>() {
        let outdated_crate = outdated_crate.context("failed to parse cargo outdated JSON")?;
        messages.extend(
            outdated_crate
                .dependencies
                .into_iter()
                .map(|dependency| format!("{}@{}", dependency.name, dependency.latest)),
        );
    }
    messages.dedup();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}
