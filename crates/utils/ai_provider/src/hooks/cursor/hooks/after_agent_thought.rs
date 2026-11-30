use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<AfterAgentThoughtInput>(input)?;
    Ok(None)
}

fn build_response() -> AfterAgentThoughtOutput {
    AfterAgentThoughtOutput {}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterAgentThoughtInput {
    text: String,
    #[serde(default)]
    duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AfterAgentThoughtOutput {}
