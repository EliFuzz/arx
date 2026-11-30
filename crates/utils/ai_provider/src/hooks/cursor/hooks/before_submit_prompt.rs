use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<BeforeSubmitPromptInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> BeforeSubmitPromptOutput {
    BeforeSubmitPromptOutput { continue_: true, user_message: None }
}

fn build_deny_response(user_message: &str) -> BeforeSubmitPromptOutput {
    BeforeSubmitPromptOutput { continue_: false, user_message: Some(user_message.to_owned()) }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BeforeSubmitPromptInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: BeforeSubmitPromptHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    prompt: String,
    #[serde(default)]
    attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attachment {
    #[serde(rename = "type")]
    attachment_type: String,
    #[serde(default)]
    file_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum BeforeSubmitPromptHookEventName {
    #[serde(rename = "beforeSubmitPrompt")]
    BeforeSubmitPrompt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BeforeSubmitPromptOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
