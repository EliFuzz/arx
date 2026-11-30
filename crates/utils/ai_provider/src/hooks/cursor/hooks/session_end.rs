use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<SessionEndInput>(input)?;
    Ok(None)
}

fn build_response() -> SessionEndOutput {
    SessionEndOutput {}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionEndInput {
    session_id: String,
    reason: SessionEndReason,
    duration_ms: u64,
    is_background_agent: bool,
    final_status: String,
    #[serde(default)]
    error_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SessionEndReason {
    Completed,
    Aborted,
    Error,
    WindowClose,
    UserClose,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SessionEndOutput {}
