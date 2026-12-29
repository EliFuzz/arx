use crate::engine::engine::Cls;
use crate::engine::opendecider::content::text;
use crate::engine::opendecider::platform::Model;
use crate::engine::opendecider::prompt::Prompt;
use crate::{
    SystemOneAnswer, SystemOneChoiceAnswer, SystemOneContent, SystemOneNoulAnswer,
    SystemOneProbabilities, SystemOneQuestion, SystemOneRequest, SystemOneResponse,
    SystemOneScoreAnswer, SystemOneUsage,
};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;

pub struct Opendecider {
    prompt: Prompt,
    model: Model,
}

fn softmax(logits: Vec<f32>) -> Vec<f64> {
    let peak = logits.iter().copied().fold(f32::MIN, f32::max);
    let exponents: Vec<f64> = logits.iter().map(|logit| f64::from(logit - peak).exp()).collect();
    let total: f64 = exponents.iter().sum();
    exponents.iter().map(|exponent| exponent / total).collect()
}

impl Opendecider {
    pub fn new(base_path: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        Ok(Self {
            prompt: Prompt::load(&base_path.join("settings.json"))?,
            model: Model::load(base_path)?,
        })
    }
}

impl Cls for Opendecider {
    fn systemone(
        &mut self,
        request: &SystemOneRequest,
    ) -> Result<SystemOneResponse, Box<dyn Error + Send + Sync>> {
        if request.images.is_some() {
            return Err("opendecider-nano does not accept images".into());
        }
        let state = text(&request.state)?;
        let mut batch = Vec::with_capacity(request.questions.len());
        let mut option_sets = Vec::with_capacity(request.questions.len());
        for (name, question) in &request.questions {
            let (instructions, options): (&SystemOneContent, Vec<(String, Option<String>)>) =
                match question {
                    SystemOneQuestion::Choice(choice) => {
                        (&choice.instructions, choice.criteria.clone().into_iter().collect())
                    }
                    SystemOneQuestion::Noul(noul) => {
                        let (yes, no) = noul.criteria.as_ref().map_or((None, None), |criteria| {
                            (criteria.true_description.clone(), criteria.false_description.clone())
                        });
                        (
                            &noul.instructions,
                            vec![
                                ("yes".into(), Some(yes.unwrap_or("Yes".into()))),
                                ("no".into(), Some(no.unwrap_or("No".into()))),
                            ],
                        )
                    }
                    SystemOneQuestion::Score(score) => (
                        &score.instructions,
                        score
                            .criteria
                            .clone()
                            .into_iter()
                            .enumerate()
                            .map(|(level, description)| (level.to_string(), Some(description)))
                            .collect(),
                    ),
                };
            let instructions = text(instructions)?;
            if instructions.trim().is_empty() || options.len() < 2 {
                return Err(format!("question '{name}': needs instructions and 2+ options").into());
            }
            batch.push(self.prompt.encode(&instructions, &options, &state)?);
            option_sets.push(options);
        }

        let logits = self.model.mask_logits(&batch, self.prompt.pad_id, self.prompt.mask_id)?;
        let expected = option_sets.iter().map(Vec::len).sum::<usize>();
        if logits.len() != expected {
            return Err(
                format!("expected {expected} option markers, found {}", logits.len()).into()
            );
        }
        let mut logits = logits.into_iter();
        let mut answers = BTreeMap::new();
        for ((name, question), options) in request.questions.iter().zip(&option_sets) {
            let probabilities = softmax(logits.by_ref().take(options.len()).collect());
            let (best, confidence) = probabilities
                .iter()
                .copied()
                .enumerate()
                .max_by(|left, right| left.1.total_cmp(&right.1))
                .unwrap_or_default();
            let by_label: SystemOneProbabilities = options
                .iter()
                .map(|(label, _)| label.clone())
                .zip(probabilities.iter().copied())
                .collect();
            let answer = match question {
                SystemOneQuestion::Choice(_) => SystemOneAnswer::Choice(SystemOneChoiceAnswer {
                    choice: options[best].0.clone(),
                    probabilities: by_label,
                    confidence,
                }),
                SystemOneQuestion::Noul(_) => {
                    SystemOneAnswer::Noul(SystemOneNoulAnswer { noul: probabilities[0] })
                }
                SystemOneQuestion::Score(_) => SystemOneAnswer::Score(SystemOneScoreAnswer {
                    score: probabilities
                        .iter()
                        .enumerate()
                        .map(|(level, probability)| level as f64 * probability)
                        .sum(),
                    legend: options
                        .iter()
                        .map(|(label, level)| (label.clone(), level.clone().unwrap_or_default()))
                        .collect(),
                    probabilities: by_label,
                    confidence,
                }),
            };
            answers.insert(name.clone(), answer);
        }
        let input_tokens = batch.iter().map(Vec::len).sum::<usize>() as u64;
        Ok(SystemOneResponse {
            model: request.model.clone(),
            answers,
            usage: SystemOneUsage { input_tokens, output_tokens: 0 },
        })
    }
}
