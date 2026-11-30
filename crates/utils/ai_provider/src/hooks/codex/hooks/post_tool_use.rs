use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_json::from_str;

use crate::hooks::codex::hooks::common::HookEventNameWire;
use crate::hooks::codex::hooks::common::PermissionMode;

pub(in crate::hooks::codex) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<PostToolUseInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> PostToolUseOutput {
    PostToolUseOutput {
        continue_: true,
        decision: None,
        hook_specific_output: None,
        reason: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_deny_response(tool_name: &str) -> PostToolUseOutput {
    PostToolUseOutput {
        continue_: true,
        decision: Some(PostToolUseDecisionWire::Block),
        hook_specific_output: None,
        reason: Some(format!("permission denied for tool '{tool_name}'")),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PostToolUseInput {
    cwd: String,
    hook_event_name: PostToolUseHookEventName,
    model: String,
    permission_mode: PermissionMode,
    session_id: String,
    tool_input: Value,
    tool_name: String,
    tool_response: Value,
    tool_use_id: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    transcript_path: Option<String>,
    turn_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PostToolUseOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision: Option<PostToolUseDecisionWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hook_specific_output: Option<PostToolUseHookSpecificOutputWire>,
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
enum PostToolUseHookEventName {
    PostToolUse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PostToolUseDecisionWire {
    Block,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PostToolUseHookSpecificOutputWire {
    hook_event_name: HookEventNameWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    #[serde(rename = "updatedMCPToolOutput", default, skip_serializing_if = "Option::is_none")]
    updated_mcp_tool_output: Option<Value>,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
