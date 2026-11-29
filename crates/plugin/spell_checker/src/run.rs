use crate::parser::validate::BuiltIn;
use crate::tokenizer::{Status, Tokenizer, check_bytes};
use anyhow::Result;
use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TypoResult {
    pub sanitized: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typos: Option<Vec<Typo>>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Typo {
    pub typo: String,
    pub corrections: Vec<String>,
}

pub fn typos(buffer: &mut Vec<u8>, fix: bool) -> Result<TypoResult> {
    let tokenizer = Tokenizer;
    let dictionary = BuiltIn;
    let mut typos = Vec::new();
    let mut replacements = Vec::new();
    let mut sanitized = false;

    for typo in check_bytes(buffer, &tokenizer, &dictionary) {
        let mut corrections = match typo.corrections {
            Status::Corrections(corrections) if !corrections.is_empty() => corrections,
            _ => continue,
        };

        if fix && corrections.len() == 1 {
            replacements.push((
                typo.offset,
                typo.typo.len(),
                corrections.pop().unwrap().into_owned(),
            ));
            continue;
        }

        typos.push(Typo {
            typo: typo.typo.into_owned(),
            corrections: corrections.into_iter().map(|c| c.into_owned()).collect(),
        });
    }

    for (offset, len, correction) in replacements.into_iter().rev() {
        let range = offset..offset + len;
        if &buffer[range.clone()] != correction.as_bytes() {
            buffer.splice(range, correction.bytes());
            sanitized = true;
        }
    }

    Ok(TypoResult { sanitized, typos: (!typos.is_empty()).then_some(typos) })
}
