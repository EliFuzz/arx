use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<AfterMcpExecutionInput>(input)?;
    Ok(None)
}

fn build_response() -> AfterMcpExecutionOutput {
    AfterMcpExecutionOutput {}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterMcpExecutionInput {
    tool_name: String,
    tool_input: String,
    result_json: String,
    duration: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AfterMcpExecutionOutput {}
