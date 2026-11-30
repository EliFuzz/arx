use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::from_str;

use crate::hooks::codex::hooks::common::PermissionMode;

pub(in crate::hooks::codex) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<StopInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> StopOutput {
    StopOutput {
        continue_: true,
        decision: None,
        reason: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_deny_response(reason: &str) -> StopOutput {
    StopOutput {
        continue_: true,
        decision: Some(StopDecisionWire::Block),
        reason: Some(reason.to_owned()),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StopInput {
    cwd: String,
    hook_event_name: StopHookEventName,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    last_assistant_message: Option<String>,
    model: String,
    permission_mode: PermissionMode,
    session_id: String,
    stop_hook_active: bool,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    transcript_path: Option<String>,
    turn_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StopOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision: Option<StopDecisionWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stop_reason: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    suppress_output: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    system_message: Option<String>,
}

fn deserialize_required_nullable_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum StopHookEventName {
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum StopDecisionWire {
    Block,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
