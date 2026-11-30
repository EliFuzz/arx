use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<SubagentStopInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> SubagentStopOutput {
    SubagentStopOutput { followup_message: None }
}

fn build_followup_response(message: &str) -> SubagentStopOutput {
    SubagentStopOutput { followup_message: Some(message.to_owned()) }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SubagentStopInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: SubagentStopHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    subagent_type: String,
    status: SubagentStopStatus,
    task: String,
    description: String,
    #[serde(default)]
    summary: Option<String>,
    duration_ms: u64,
    message_count: u32,
    tool_call_count: u32,
    #[serde(default)]
    loop_count: u32,
    #[serde(default)]
    modified_files: Vec<String>,
    #[serde(default)]
    agent_transcript_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum SubagentStopHookEventName {
    #[serde(rename = "subagentStop")]
    SubagentStop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SubagentStopStatus {
    Completed,
    Error,
    Aborted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SubagentStopOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    followup_message: Option<String>,
}
