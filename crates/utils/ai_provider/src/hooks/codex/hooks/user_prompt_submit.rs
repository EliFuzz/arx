use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::from_str;

use crate::hooks::codex::hooks::common::HookEventNameWire;
use crate::hooks::codex::hooks::common::PermissionMode;

pub(in crate::hooks::codex) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<UserPromptSubmitInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> UserPromptSubmitOutput {
    UserPromptSubmitOutput {
        continue_: true,
        decision: None,
        hook_specific_output: None,
        reason: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_deny_response(reason: &str) -> UserPromptSubmitOutput {
    UserPromptSubmitOutput {
        continue_: true,
        decision: Some(UserPromptSubmitDecisionWire::Block),
        hook_specific_output: None,
        reason: Some(reason.to_owned()),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_context_response(additional_context: &str) -> UserPromptSubmitOutput {
    UserPromptSubmitOutput {
        continue_: true,
        decision: None,
        hook_specific_output: Some(UserPromptSubmitHookSpecificOutputWire {
            hook_event_name: HookEventNameWire::UserPromptSubmit,
            additional_context: Some(additional_context.to_owned()),
        }),
        reason: None,
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UserPromptSubmitInput {
    cwd: String,
    hook_event_name: UserPromptSubmitHookEventName,
    model: String,
    permission_mode: PermissionMode,
    prompt: String,
    session_id: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    transcript_path: Option<String>,
    turn_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UserPromptSubmitOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision: Option<UserPromptSubmitDecisionWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hook_specific_output: Option<UserPromptSubmitHookSpecificOutputWire>,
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
enum UserPromptSubmitHookEventName {
    UserPromptSubmit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum UserPromptSubmitDecisionWire {
    Block,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UserPromptSubmitHookSpecificOutputWire {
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
