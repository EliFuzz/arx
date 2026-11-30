use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<PostToolUseFailureInput>(input)?;
    Ok(None)
}

fn build_response() -> PostToolUseFailureOutput {
    PostToolUseFailureOutput {}
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PostToolUseFailureInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: PostToolUseFailureHookEventName,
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
    error_message: String,
    failure_type: PostToolUseFailureType,
    duration: u64,
    is_interrupt: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum PostToolUseFailureHookEventName {
    #[serde(rename = "postToolUseFailure")]
    PostToolUseFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PostToolUseFailureType {
    Error,
    Timeout,
    PermissionDenied,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PostToolUseFailureOutput {}
