use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::from_str;

use crate::hooks::codex::hooks::common::HookEventNameWire;
use crate::hooks::codex::hooks::common::PermissionMode;

pub(in crate::hooks::codex) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<SessionStartInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> SessionStartOutput {
    SessionStartOutput {
        continue_: true,
        hook_specific_output: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_deny_response(reason: &str) -> SessionStartOutput {
    SessionStartOutput {
        continue_: false,
        hook_specific_output: None,
        stop_reason: Some(reason.to_owned()),
        suppress_output: false,
        system_message: None,
    }
}

fn build_context_response(additional_context: &str) -> SessionStartOutput {
    SessionStartOutput {
        continue_: true,
        hook_specific_output: Some(SessionStartHookSpecificOutputWire {
            hook_event_name: HookEventNameWire::SessionStart,
            additional_context: Some(additional_context.to_owned()),
        }),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionStartInput {
    cwd: String,
    hook_event_name: SessionStartHookEventName,
    model: String,
    permission_mode: PermissionMode,
    session_id: String,
    source: SessionStartSource,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    transcript_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SessionStartOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hook_specific_output: Option<SessionStartHookSpecificOutputWire>,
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
enum SessionStartHookEventName {
    SessionStart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SessionStartSource {
    Startup,
    Resume,
    Clear,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SessionStartHookSpecificOutputWire {
    hook_event_name: HookEventNameWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
