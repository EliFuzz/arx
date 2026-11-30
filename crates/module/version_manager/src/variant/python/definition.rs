use anyhow::{Context, Result};
use serde_json::from_str;

use crate::variant::python::pip::PipEntry;
use crate::variant::python::poetry::PoetryEntry;
use crate::variant::python::uv::UvEntry;
use crate::variant::{VersionManager, VersionManagerIssue};

pub const VERSION_MANAGER_UV: VersionManager = VersionManager {
    config_files: &["uv.lock"],
    cmd: "uv",
    check_args: &["pip", "list", "--outdated", "--format", "json"],
    update_args: Some(&["lock", "--upgrade"]),
    parse: parse_uv,
};

pub const VERSION_MANAGER_POETRY: VersionManager = VersionManager {
    config_files: &["poetry.lock"],
    cmd: "poetry",
    check_args: &["show", "--outdated", "--format", "json"],
    update_args: Some(&["update", "--lock"]),
    parse: parse_poetry,
};

pub const VERSION_MANAGER_PIP: VersionManager = VersionManager {
    config_files: &["requirements.txt"],
    cmd: "pip",
    check_args: &["list", "--outdated", "--format=json"],
    update_args: Some(&["install", "--upgrade", "-r", "requirements.txt"]),
    parse: parse_pip,
};

fn parse_uv(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let entries: Vec<UvEntry> = from_str(stdout).context("failed to parse uv JSON")?;
    let messages: Vec<_> = entries
        .into_iter()
        .map(|entry| format!("{}@{}", entry.name, entry.latest_version))
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_poetry(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let entries: Vec<PoetryEntry> = from_str(stdout).context("failed to parse poetry JSON")?;
    let messages: Vec<_> = entries
        .into_iter()
        .filter_map(|entry| {
            if entry.version == entry.latest_version {
                return None;
            }
            Some(format!("{}@{}", entry.name, entry.latest_version))
        })
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_pip(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let entries: Vec<PipEntry> = from_str(stdout).context("failed to parse pip JSON")?;
    let messages: Vec<_> = entries
        .into_iter()
        .filter_map(|entry| {
            if entry.version == entry.latest_version {
                return None;
            }
            Some(format!("{}@{}", entry.name, entry.latest_version))
        })
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}
