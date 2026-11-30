use crate::variant::{VersionManager, VersionManagerIssue};
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Deserializer;

pub const VERSION_MANAGER_GO: VersionManager = VersionManager {
    config_files: &["go.mod"],
    cmd: "go",
    check_args: &["list", "-m", "-u", "-json", "all"],
    update_args: Some(&["get", "-u", "./..."]),
    parse: parse_go,
};

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(in crate::variant::go) struct GoModule {
    pub(in crate::variant::go) path: String,
    pub(in crate::variant::go) update: Option<GoModuleUpdate>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(in crate::variant::go) struct GoModuleUpdate {
    pub(in crate::variant::go) version: String,
}

fn parse_go(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let mut messages = Vec::new();
    for module in Deserializer::from_str(stdout).into_iter::<GoModule>() {
        let module = module.context("failed to parse go JSON")?;
        if let Some(update) = module.update {
            messages.push(format!("{}@{}", module.path, update.version));
        }
    }
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}
