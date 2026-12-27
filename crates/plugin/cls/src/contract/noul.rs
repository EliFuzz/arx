use serde::{Deserialize, Serialize};

use crate::contract::systemone::SystemOneContent;

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneNoulQuestion {
    pub instructions: SystemOneContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<SystemOneNoulCriteria>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemOneNoulCriteria {
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    pub false_description: Option<String>,
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    pub true_description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemOneNoulAnswer {
    pub noul: f64,
}
