use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<AfterShellExecutionInput>(input)?;
    Ok(None)
}

fn build_response() -> AfterShellExecutionOutput {
    AfterShellExecutionOutput {}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterShellExecutionInput {
    session_id: String,
    command: String,
    output: String,
    exit_code: i32,
    cwd: String,
    #[serde(default)]
    duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AfterShellExecutionOutput {}
