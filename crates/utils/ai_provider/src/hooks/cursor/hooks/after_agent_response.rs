use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<AfterAgentResponseInput>(input)?;
    Ok(None)
}

fn build_response() -> AfterAgentResponseOutput {
    AfterAgentResponseOutput {}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterAgentResponseInput {
    conversation_id: String,
    generation_id: String,
    model: String,
    #[serde(default)]
    model_id: Option<String>,
    text: String,
    hook_event_name: AfterAgentResponseHookEventName,
    cursor_version: String,
    workspace_roots: Vec<String>,
    #[serde(default)]
    user_email: Option<String>,
    #[serde(default)]
    transcript_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum AfterAgentResponseHookEventName {
    #[serde(rename = "afterAgentResponse")]
    AfterAgentResponse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AfterAgentResponseOutput {}
