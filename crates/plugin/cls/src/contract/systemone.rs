use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};

use crate::contract::choice::{SystemOneChoiceAnswer, SystemOneChoiceQuestion};
use crate::contract::noul::{SystemOneNoulAnswer, SystemOneNoulQuestion};
use crate::contract::score::{SystemOneScoreAnswer, SystemOneScoreQuestion};

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SystemOneContent {
    Text(String),
    Object(Map<String, Value>),
    Array(Vec<Value>),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SystemOneKeepAlive {
    Duration(String),
    Seconds(Number),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SystemOneQuestion {
    Choice(SystemOneChoiceQuestion),
    Noul(SystemOneNoulQuestion),
    Score(SystemOneScoreQuestion),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneRequest {
    pub model: String,
    pub state: SystemOneContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<String>>,
    pub questions: BTreeMap<String, SystemOneQuestion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<SystemOneKeepAlive>,
}

pub type SystemOneProbabilities = BTreeMap<String, f64>;
pub type SystemOneConfidence = f64;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SystemOneAnswer {
    Choice(SystemOneChoiceAnswer),
    Noul(SystemOneNoulAnswer),
    Score(SystemOneScoreAnswer),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneResponse {
    pub model: String,
    pub answers: BTreeMap<String, SystemOneAnswer>,
    pub usage: SystemOneUsage,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneErrorResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signin_url: Option<String>,
}
