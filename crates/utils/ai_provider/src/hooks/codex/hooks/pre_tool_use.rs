use crate::hooks::codex::hooks::common::HookEventNameWire;
use crate::hooks::codex::hooks::common::PermissionMode;
use crate::hooks::codex::hooks::common::denied_message;
use crate::hooks::hook::HookOutput;
use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_json::from_str;
use serde_json::to_string;

pub type PreToolUseCallback = fn(&PreToolUseInput) -> Result<Option<HookOutput>>;
pub type PreToolUseHookFn = fn(&str, PreToolUseCallback) -> Result<Option<String>>;

pub(in crate::hooks::codex) fn process(
    input: &str,
    callback: PreToolUseCallback,
) -> Result<Option<String>> {
    let request = from_str::<PreToolUseInput>(input)?;
    match handle(request, callback)? {
        Some(response) => Ok(Some(to_string(&response)?)),
        None => Ok(None),
    }
}

fn handle(
    request: PreToolUseInput,
    callback: PreToolUseCallback,
) -> Result<Option<PreToolUseOutput>> {
    match callback(&request)? {
        Some(output) => Ok(Some(build_deny_response(&request.tool_name, output.reason))),
        None => Ok(None),
    }
}

fn build_deny_response(tool_name: &str, reason: Option<String>) -> PreToolUseOutput {
    let permission_decision_reason =
        reason.as_deref().map(|reason| denied_message(tool_name, reason));
    PreToolUseOutput {
        continue_: true,
        decision: None,
        hook_specific_output: Some(PreToolUseHookSpecificOutputWire {
            hook_event_name: HookEventNameWire::PreToolUse,
            additional_context: None,
            permission_decision: Some(PreToolUsePermissionDecisionWire::Deny),
            permission_decision_reason,
            updated_input: None,
        }),
        reason: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreToolUseInput {
    pub cwd: String,
    pub hook_event_name: PreToolUseHookEventName,
    pub model: String,
    pub permission_mode: PermissionMode,
    pub session_id: String,
    pub tool_input: Value,
    pub tool_name: String,
    pub tool_use_id: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    pub transcript_path: Option<String>,
    pub turn_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PreToolUseOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision: Option<PreToolUseDecisionWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hook_specific_output: Option<PreToolUseHookSpecificOutputWire>,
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
pub enum PreToolUseHookEventName {
    PreToolUse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PreToolUseDecisionWire {
    Approve,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PreToolUsePermissionDecisionWire {
    Allow,
    Deny,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PreToolUseHookSpecificOutputWire {
    hook_event_name: HookEventNameWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    permission_decision: Option<PreToolUsePermissionDecisionWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    permission_decision_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_input: Option<Value>,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
