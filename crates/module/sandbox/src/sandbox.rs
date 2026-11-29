use crate::config::{FileAccess::Write, FilesystemConfig, FilesystemConfigItem, SandboxConfig};
use crate::os::sandbox_exec;
use anyhow::anyhow;
use anyhow::{Context, Result};
use serde_json::from_str;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub struct ExecOutput {
    pub success: bool,
    pub message: String,
}

pub async fn sandbox_run(config: &str, cwd: &Path, command: &str) -> Result<ExecOutput> {
    let cwd = cwd
        .canonicalize()
        .map_err(|error| anyhow!("invalid sandbox base path: {}: {error}", cwd.display()))?;
    let mut parsed_config: SandboxConfig =
        from_str(config).context("failed to parse config JSON")?;
    parsed_config
        .filesystem
        .get_or_insert_with(FilesystemConfig::default)
        .allow
        .get_or_insert_with(Vec::new)
        .push(FilesystemConfigItem {
            path: format!("{}/**", cwd.to_string_lossy()),
            access: Write,
        });

    sandbox_exec(&parsed_config, cwd, command).await
}
