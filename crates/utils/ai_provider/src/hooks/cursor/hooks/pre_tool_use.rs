use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_str};

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<PreToolUseInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> PreToolUseOutput {
    PreToolUseOutput {
        permission: PreToolUsePermission::Allow,
        user_message: None,
        agent_message: None,
        updated_input: None,
    }
}

fn build_deny_response(user_message: &str, agent_message: Option<&str>) -> PreToolUseOutput {
    PreToolUseOutput {
        permission: PreToolUsePermission::Deny,
        user_message: Some(user_message.to_owned()),
        agent_message: agent_message.map(|s| s.to_owned()),
        updated_input: None,
    }
}

fn build_ask_response(user_message: &str, agent_message: Option<&str>) -> PreToolUseOutput {
    PreToolUseOutput {
        permission: PreToolUsePermission::Ask,
        user_message: Some(user_message.to_owned()),
        agent_message: agent_message.map(|s| s.to_owned()),
        updated_input: None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreToolUseInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: PreToolUseHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    tool_name: String,
    tool_input: Value,
    tool_use_id: String,
    cwd: String,
    #[serde(default)]
    agent_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum PreToolUseHookEventName {
    #[serde(rename = "preToolUse")]
    PreToolUse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PreToolUsePermission {
    Allow,
    Deny,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PreToolUseOutput {
    permission: PreToolUsePermission,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agent_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_input: Option<Value>,
}
