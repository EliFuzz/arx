use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<BeforeReadFileInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> BeforeReadFileOutput {
    BeforeReadFileOutput { permission: BeforeReadFilePermission::Allow, user_message: None }
}

fn build_deny_response(user_message: &str) -> BeforeReadFileOutput {
    BeforeReadFileOutput {
        permission: BeforeReadFilePermission::Deny,
        user_message: Some(user_message.to_owned()),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BeforeReadFileInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: BeforeReadFileHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    file_path: String,
    content: String,
    #[serde(default)]
    attachments: Vec<BeforeReadFileAttachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BeforeReadFileAttachment {
    #[serde(rename = "type")]
    attachment_type: BeforeReadFileAttachmentType,
    file_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum BeforeReadFileAttachmentType {
    File,
    Rule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum BeforeReadFileHookEventName {
    #[serde(rename = "beforeReadFile")]
    BeforeReadFile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum BeforeReadFilePermission {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BeforeReadFileOutput {
    permission: BeforeReadFilePermission,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
}
