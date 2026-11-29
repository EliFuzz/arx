use crate::permissions::permissions_config::{
    PermissionDecision, PermissionRules, Permissions, PermissionsConfig,
};
use anyhow::{Context, Result};
use regex::RegexSet;
use serde_json::from_str;
use std::collections::HashMap;
use std::env::var_os;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::sync::OnceLock;

static VALIDATOR: OnceLock<HashMap<String, Permissions<RegexSet>>> = OnceLock::new();

pub fn init_permission_config() -> Result<&'static HashMap<String, Permissions<RegexSet>>> {
    VALIDATOR.get().map(Ok).unwrap_or_else(load_validator)
}

fn load_validator() -> Result<&'static HashMap<String, Permissions<RegexSet>>> {
    let path = home_dir().context("resolve home directory")?.join(".arx/config.json");
    let compiled = match path.exists() {
        true => load_from_path(&path)?,
        false => HashMap::new(),
    };
    Ok(VALIDATOR.get_or_init(|| compiled))
}

fn decide(tool: &str, command: &str) -> PermissionDecision {
    VALIDATOR.get().map(|v| decide_with(v, tool, command)).unwrap_or(PermissionDecision::Allow)
}

pub fn is_command_allowed(tool: &str, command: &str) -> bool {
    matches!(decide(tool, command), PermissionDecision::Allow)
}

fn compile(cfg: PermissionsConfig) -> Result<HashMap<String, Permissions<RegexSet>>> {
    let staged = cfg.permissions.into_iter().flat_map(stage_entry).fold(
        HashMap::<String, [Vec<String>; 3]>::new(),
        |mut acc, (kind, tool, pattern)| {
            acc.entry(tool).or_default()[kind].push(pattern);
            acc
        },
    );
    staged
        .into_iter()
        .map(|(tool, [d, a, al])| {
            Ok((
                tool,
                Permissions {
                    deny: compile_set(&d)?,
                    ask: compile_set(&a)?,
                    allow: compile_set(&al)?,
                },
            ))
        })
        .collect()
}

fn decide_with(
    rules: &HashMap<String, Permissions<RegexSet>>,
    tool: &str,
    command: &str,
) -> PermissionDecision {
    rules
        .get(tool)
        .map(|r| match r {
            r if r.deny.is_match(command) => PermissionDecision::Deny,
            r if r.ask.is_match(command) => PermissionDecision::Ask,
            r if r.allow.is_empty() || r.allow.is_match(command) => PermissionDecision::Allow,
            _ => PermissionDecision::Deny,
        })
        .unwrap_or(PermissionDecision::Allow)
}

fn load_from_path(path: &PathBuf) -> Result<HashMap<String, Permissions<RegexSet>>> {
    let raw = read_to_string(path)
        .with_context(|| format!("read permissions config: {}", path.display()))?;
    let cfg: PermissionsConfig =
        from_str(&raw).with_context(|| format!("parse permissions config: {}", path.display()))?;
    compile(cfg)
}

fn stage_entry(p: PermissionRules) -> impl Iterator<Item = (usize, String, String)> {
    p.deny
        .into_iter()
        .map(|r| (0usize, r))
        .chain(p.ask.into_iter().map(|r| (1usize, r)))
        .chain(p.allow.into_iter().map(|r| (2usize, r)))
        .map(|(kind, r)| (kind, r.tool, r.pattern.unwrap_or_else(|| ".*".into())))
}

fn compile_set(patterns: &[String]) -> Result<RegexSet> {
    let prepared: Vec<String> = patterns
        .iter()
        .map(|p| {
            let head = match p.starts_with('*') {
                true => "(?m)",
                false => "(?m)(?s:.*)",
            };
            let tail = match p.ends_with('*') {
                true => "",
                false => "(?s:.*)",
            };
            format!("{head}{p}{tail}")
        })
        .collect();
    RegexSet::new(&prepared).with_context(|| format!("compile permission patterns: {prepared:?}"))
}

#[cfg(not(target_os = "windows"))]
fn home_dir() -> Option<PathBuf> {
    var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

#[cfg(target_os = "windows")]
fn home_dir() -> Option<PathBuf> {
    var_os("USERPROFILE").filter(|h| !h.is_empty()).map(PathBuf::from).or_else(|| {
        let drive = var_os("HOMEDRIVE").filter(|h| !h.is_empty())?;
        let path = var_os("HOMEPATH").filter(|h| !h.is_empty())?;
        let mut joined = std::ffi::OsString::from(drive);
        joined.push(path);
        Some(PathBuf::from(joined))
    })
}
