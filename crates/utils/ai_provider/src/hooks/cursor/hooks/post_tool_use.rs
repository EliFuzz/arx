use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_str};

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<PostToolUseInput>(input)?;
    Ok(None)
}

fn build_response() -> PostToolUseOutput {
    PostToolUseOutput { additional_context: None, updated_mcp_tool_output: None }
}

fn build_context_response(additional_context: &str) -> PostToolUseOutput {
    PostToolUseOutput {
        additional_context: Some(additional_context.to_owned()),
        updated_mcp_tool_output: None,
    }
}

fn build_mcp_output_response(updated_mcp_tool_output: Value) -> PostToolUseOutput {
    PostToolUseOutput {
        additional_context: None,
        updated_mcp_tool_output: Some(updated_mcp_tool_output),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PostToolUseInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    model_params: Option<Vec<ModelParam>>,
    hook_event_name: PostToolUseHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
    tool_name: String,
    tool_input: Value,
    tool_output: String,
    tool_use_id: String,
    cwd: String,
    duration: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelParam {
    id: String,
    value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum PostToolUseHookEventName {
    #[serde(rename = "postToolUse")]
    PostToolUse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PostToolUseOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    updated_mcp_tool_output: Option<Value>,
}
