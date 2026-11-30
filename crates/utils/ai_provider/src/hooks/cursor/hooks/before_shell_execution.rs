use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<BeforeShellExecutionInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> BeforeShellExecutionOutput {
    BeforeShellExecutionOutput {
        permission: BeforeShellExecutionPermission::Allow,
        user_message: None,
        agent_message: None,
    }
}

fn build_deny_response(
    user_message: &str,
    agent_message: Option<&str>,
) -> BeforeShellExecutionOutput {
    BeforeShellExecutionOutput {
        permission: BeforeShellExecutionPermission::Deny,
        user_message: Some(user_message.to_owned()),
        agent_message: agent_message.map(|s| s.to_owned()),
    }
}

fn build_ask_response(
    user_message: &str,
    agent_message: Option<&str>,
) -> BeforeShellExecutionOutput {
    BeforeShellExecutionOutput {
        permission: BeforeShellExecutionPermission::Ask,
        user_message: Some(user_message.to_owned()),
        agent_message: agent_message.map(|s| s.to_owned()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BeforeShellExecutionInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: BeforeShellExecutionHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    command: String,
    cwd: String,
    #[serde(default)]
    sandbox: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum BeforeShellExecutionHookEventName {
    #[serde(rename = "beforeShellExecution")]
    BeforeShellExecution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum BeforeShellExecutionPermission {
    Allow,
    Deny,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BeforeShellExecutionOutput {
    permission: BeforeShellExecutionPermission,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agent_message: Option<String>,
}
