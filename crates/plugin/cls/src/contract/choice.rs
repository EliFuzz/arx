use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::contract::systemone::{SystemOneConfidence, SystemOneContent, SystemOneProbabilities};

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneChoiceQuestion {
    pub instructions: SystemOneContent,
    pub criteria: BTreeMap<String, Option<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneChoiceAnswer {
    pub choice: String,
    pub probabilities: SystemOneProbabilities,
    pub confidence: SystemOneConfidence,
}
