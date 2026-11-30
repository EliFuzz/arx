use std::collections::HashMap;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

pub(in crate::hooks::cursor) fn process(input: &str) -> Result<Option<String>> {
    let _ = from_str::<SessionStartInput>(input)?;
    Ok(None)
}

fn build_allow_response() -> SessionStartOutput {
    SessionStartOutput { continue_: true, additional_context: None, env: None, user_message: None }
}

fn build_deny_response(reason: &str) -> SessionStartOutput {
    SessionStartOutput {
        continue_: false,
        additional_context: None,
        env: None,
        user_message: Some(reason.to_owned()),
    }
}

fn build_env_response(env: HashMap<String, String>) -> SessionStartOutput {
    SessionStartOutput {
        continue_: true,
        additional_context: None,
        env: Some(env),
        user_message: None,
    }
}

fn build_context_response(additional_context: &str) -> SessionStartOutput {
    SessionStartOutput {
        continue_: true,
        additional_context: Some(additional_context.to_owned()),
        env: None,
        user_message: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionStartInput {
    session_id: String,
    is_background_agent: bool,
    #[serde(default)]
    composer_mode: Option<ComposerMode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ComposerMode {
    Agent,
    Ask,
    Edit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SessionStartOutput {
    #[serde(rename = "continue", default = "default_continue", skip_serializing_if = "is_true")]
    continue_: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    env: Option<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    user_message: Option<String>,
}

const fn default_continue() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
