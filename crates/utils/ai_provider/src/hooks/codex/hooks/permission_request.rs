use crate::hooks::codex::hooks::common::HookEventNameWire;
use crate::hooks::codex::hooks::common::PermissionMode;
use crate::hooks::codex::hooks::common::denied_message;
use crate::hooks::hook::HookOutput;
use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_json::from_str;
use serde_json::to_string;

pub type PermissionRequestCallback = fn(&PermissionRequestInput) -> Result<Option<HookOutput>>;
pub type PermissionRequestHookFn = fn(&str, PermissionRequestCallback) -> Result<Option<String>>;

pub(in crate::hooks::codex) fn process(
    input: &str,
    callback: PermissionRequestCallback,
) -> Result<Option<String>> {
    let request = from_str::<PermissionRequestInput>(input)?;
    match handle(request, callback)? {
        Some(response) => Ok(Some(to_string(&response)?)),
        None => Ok(None),
    }
}

fn handle(
    request: PermissionRequestInput,
    callback: PermissionRequestCallback,
) -> Result<Option<PermissionRequestOutput>> {
    match callback(&request)? {
        Some(output) => Ok(Some(build_deny_response(&request.tool_name, output.reason))),
        None => Ok(Some(build_allow_response())),
    }
}

fn build_allow_response() -> PermissionRequestOutput {
    PermissionRequestOutput {
        continue_: true,
        hook_specific_output: Some(PermissionRequestHookSpecificOutputWire {
            hook_event_name: HookEventNameWire::PermissionRequest,
            decision: Some(PermissionRequestDecisionWire {
                behavior: PermissionRequestBehaviorWire::Allow,
                interrupt: false,
                message: None,
                updated_input: None,
                updated_permissions: None,
            }),
        }),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

fn build_deny_response(tool_name: &str, reason: Option<String>) -> PermissionRequestOutput {
    PermissionRequestOutput {
        continue_: true,
        hook_specific_output: Some(PermissionRequestHookSpecificOutputWire {
            hook_event_name: HookEventNameWire::PermissionRequest,
            decision: Some(PermissionRequestDecisionWire {
                behavior: PermissionRequestBehaviorWire::Deny,
                interrupt: false,
                message: reason.as_deref().map(|reason| denied_message(tool_name, reason)),
                updated_input: None,
                updated_permissions: None,
            }),
        }),
        stop_reason: None,
        suppress_output: false,
        system_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionRequestInput {
    pub cwd: String,
    pub hook_event_name: PermissionRequestHookEventName,
    pub model: String,
    pub permission_mode: PermissionMode,
    pub session_id: String,
    pub tool_input: Value,
    pub tool_name: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    pub transcript_path: Option<String>,
    pub turn_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PermissionRequestOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hook_specific_output: Option<PermissionRequestHookSpecificOutputWire>,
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
pub enum PermissionRequestHookEventName {
    PermissionRequest,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PermissionRequestHookSpecificOutputWire {
    hook_event_name: HookEventNameWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision: Option<PermissionRequestDecisionWire>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PermissionRequestDecisionWire {
    behavior: PermissionRequestBehaviorWire,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    interrupt: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_input: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_permissions: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PermissionRequestBehaviorWire {
    Allow,
    Deny,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
