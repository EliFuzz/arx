use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NetworkConfig {
    pub(crate) allow: Option<Vec<NetworkConfigItem>>,
    #[serde(default = "default_network_timeout")]
    pub(crate) timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NetworkConfigItem {
    pub(crate) address: String,
    pub(crate) protocol: NetworkProtocol,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum NetworkProtocol {
    Http,
    Socket,
    MachLookup,
    UnixSocket,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FilesystemConfig {
    pub(crate) allow: Option<Vec<FilesystemConfigItem>>,
    #[serde(default = "default_filesystem_timeout")]
    pub(crate) timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FilesystemConfigItem {
    pub(crate) path: String,
    pub(crate) access: FileAccess,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FileAccess {
    Read,
    Write,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SandboxConfig {
    pub(crate) network: Option<NetworkConfig>,
    pub(crate) filesystem: Option<FilesystemConfig>,
    pub(crate) environment: Option<EnvironmentConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct EnvironmentConfig {
    #[serde(default)]
    pub(crate) allow: Vec<EnvironmentConfigItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct EnvironmentConfigItem {
    pub(crate) name: String,
}

fn default_network_timeout() -> u64 {
    30
}

fn default_filesystem_timeout() -> u64 {
    10
}

impl Default for FilesystemConfig {
    fn default() -> Self {
        Self { allow: None, timeout: default_filesystem_timeout() }
    }
}
