use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::hooks::permissions) struct PermissionsConfig {
    pub(in crate::hooks::permissions) permissions: Vec<PermissionRules>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::hooks::permissions) enum PermissionDecision {
    Allow,
    Deny,
    Ask,
}

pub(in crate::hooks::permissions) type PermissionRules = Permissions<Vec<PermissionRule>>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(serialize = "T: Serialize + IsEmpty", deserialize = "T: Deserialize<'de> + Default")
)]
pub struct Permissions<T> {
    #[serde(default, skip_serializing_if = "IsEmpty::is_empty")]
    pub(in crate::hooks::permissions) allow: T,
    #[serde(default, skip_serializing_if = "IsEmpty::is_empty")]
    pub(in crate::hooks::permissions) deny: T,
    #[serde(default, skip_serializing_if = "IsEmpty::is_empty")]
    pub(in crate::hooks::permissions) ask: T,
}

impl<T: PartialEq> PartialEq for Permissions<T> {
    fn eq(&self, other: &Self) -> bool {
        self.allow == other.allow && self.deny == other.deny && self.ask == other.ask
    }
}

impl<T: Eq> Eq for Permissions<T> {}

trait IsEmpty {
    fn is_empty(&self) -> bool;
}

impl<T> IsEmpty for Vec<T> {
    fn is_empty(&self) -> bool {
        Vec::is_empty(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::hooks::permissions) struct PermissionRule {
    pub(in crate::hooks::permissions) tool: String,
    pub(in crate::hooks::permissions) pattern: Option<String>,
}

impl Serialize for PermissionRule {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match &self.pattern {
            Some(p) => s.serialize_str(&format!("{}({p})", self.tool)),
            None => s.serialize_str(&self.tool),
        }
    }
}

const TOOLS: &[&str] = &[
    "Bash",
    "Edit",
    "Write",
    "Read",
    "Glob",
    "Grep",
    "WebSearch",
    "WebFetch",
    "apply_patch",
    "startup",
    "resume",
    "clear",
];

impl<'de> Deserialize<'de> for PermissionRule {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        if raw.starts_with("mcp__") && raw.len() > "mcp__".len() && !raw[5..].starts_with("__") {
            return Ok(Self { tool: raw, pattern: None });
        }
        for tool in TOOLS {
            if let Some(rest) = raw.strip_prefix(tool) {
                if rest.is_empty() {
                    return Ok(Self { tool: (*tool).into(), pattern: None });
                }
                if let Some(p) = rest
                    .strip_prefix('(')
                    .and_then(|r| r.strip_suffix(')'))
                    .filter(|p| !p.is_empty())
                {
                    return Ok(Self { tool: (*tool).into(), pattern: Some(p.into()) });
                }
            }
        }
        Err(D::Error::custom(format!("invalid rule '{raw}'")))
    }
}
