use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::contract::systemone::{SystemOneConfidence, SystemOneContent, SystemOneProbabilities};

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneScoreQuestion {
    pub instructions: SystemOneContent,
    pub criteria: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneScoreAnswer {
    pub score: f64,
    pub legend: BTreeMap<String, String>,
    pub probabilities: SystemOneProbabilities,
    pub confidence: SystemOneConfidence,
}
