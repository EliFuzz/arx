use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::from_str;

use crate::variant::node::npm::NpmOutdatedEntry;
use crate::variant::node::pnpm::PnpmEntry;
use crate::variant::node::yarn::{YarnOutdatedEntry, YarnOutdatedRecord};
use crate::variant::{VersionManager, VersionManagerIssue};

pub const VERSION_MANAGER_PNPM: VersionManager = VersionManager {
    config_files: &["pnpm-lock.yaml", "pnpm-workspace.yaml"],
    cmd: "pnpm",
    check_args: &["outdated", "--format", "json"],
    update_args: Some(&["update", "--latest"]),
    parse: parse_pnpm,
};

pub const VERSION_MANAGER_YARN: VersionManager = VersionManager {
    config_files: &["yarn.lock"],
    cmd: "yarn",
    check_args: &["outdated", "--json"],
    update_args: Some(&["upgrade", "--latest"]),
    parse: parse_yarn,
};

pub const VERSION_MANAGER_NPM: VersionManager = VersionManager {
    config_files: &["package-lock.json"],
    cmd: "npm",
    check_args: &["outdated", "--json"],
    update_args: Some(&["update", "--save", "--json"]),
    parse: parse_npm,
};

fn parse_pnpm(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let entries: BTreeMap<String, PnpmEntry> =
        from_str(stdout).context("failed to parse pnpm JSON")?;
    let messages: Vec<_> = entries
        .into_iter()
        .filter_map(|(name, entry)| entry.latest.map(|version| format!("{name}@{version}")))
        .collect();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_yarn(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let mut messages = Vec::new();
    for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
        let record: YarnOutdatedRecord =
            from_str(line).context("failed to parse yarn JSON line")?;
        match record {
            YarnOutdatedRecord::Table { data } => {
                messages.extend(data.body.into_iter().filter_map(YarnOutdatedEntry::into_message));
            }
            YarnOutdatedRecord::Other => {}
        }
    }

    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}

fn parse_npm(stdout: &str) -> Result<Option<VersionManagerIssue>> {
    let entries: BTreeMap<String, NpmOutdatedEntry> =
        from_str(stdout).context("failed to parse npm JSON")?;
    let mut messages = Vec::new();
    for (name, entry) in entries {
        match entry {
            NpmOutdatedEntry::Package(package) => {
                messages.push(format!("{name}@{}", package.latest));
            }
            NpmOutdatedEntry::Packages(packages) => {
                messages.extend(
                    packages.into_iter().map(|package| format!("{name}@{}", package.latest)),
                );
            }
        }
    }
    messages.dedup();
    Ok((!messages.is_empty()).then(|| VersionManagerIssue { message: messages.join(";") }))
}
