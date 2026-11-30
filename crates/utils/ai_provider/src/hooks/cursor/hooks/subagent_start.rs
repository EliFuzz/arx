use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<SubagentStartInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> SubagentStartOutput {
    SubagentStartOutput { permission: SubagentStartPermission::Allow, user_message: None }
}

fn build_deny_response(user_message: &str) -> SubagentStartOutput {
    SubagentStartOutput {
        permission: SubagentStartPermission::Deny,
        user_message: Some(user_message.to_owned()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SubagentStartInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: SubagentStartHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    subagent_id: String,
    subagent_type: String,
    #[serde(default)]
    task: Option<String>,
    parent_conversation_id: String,
    tool_call_id: String,
    #[serde(default)]
    subagent_model: Option<String>,
    #[serde(default)]
    is_parallel_worker: bool,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    git_branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum SubagentStartHookEventName {
    #[serde(rename = "subagentStart")]
    SubagentStart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SubagentStartPermission {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SubagentStartOutput {
    permission: SubagentStartPermission,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
}
