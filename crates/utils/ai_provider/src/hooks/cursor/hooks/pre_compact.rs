use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<PreCompactInput>(input)?;
    Ok(None)
}

fn build_response(user_message: &str) -> PreCompactOutput {
    PreCompactOutput { user_message: Some(user_message.to_owned()) }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreCompactInput {
    trigger: PreCompactTrigger,
    context_usage_percent: u64,
    context_tokens: u64,
    context_window_size: u64,
    message_count: u64,
    messages_to_compact: u64,
    is_first_compaction: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PreCompactTrigger {
    Auto,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PreCompactOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
}
