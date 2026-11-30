use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<StopInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> StopOutput {
    StopOutput { followup_message: None }
}

fn build_followup_response(message: &str) -> StopOutput {
    StopOutput { followup_message: Some(message.to_owned()) }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StopInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    hook_event_name: StopHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    status: StopStatus,
    loop_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum StopHookEventName {
    #[serde(rename = "stop")]
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum StopStatus {
    Completed,
    Aborted,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StopOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    followup_message: Option<String>,
}
