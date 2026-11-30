use anyhow::Result;
use utils_matcher::vectorscan::runtime::{Span, replace_spans};

use crate::database::database;
use crate::locator::locator;
use crate::metadata::{RULES, RuleMetadata};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct SanitizeResult {
    pub sanitized: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typos: Option<Vec<Typo>>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct Typo {
    pub typo: String,
    pub corrections: Vec<String>,
}

pub fn sanitize(buffer: &mut Vec<u8>, fix: bool) -> Result<SanitizeResult> {
    let matches = database().scan_collect(buffer)?;
    let spans = locator().resolve(buffer, &matches);
    let mut typos = Vec::new();
    let mut sanitized = false;

    match (fix, spans.is_empty()) {
        (_, true) => {}
        (true, false) => {
            *buffer = replace_spans(buffer, spans, replace);
            sanitized = true;
        }
        (false, false) => typos = collect_errors(buffer, spans),
    }

    Ok(SanitizeResult { sanitized, typos: (!typos.is_empty()).then_some(typos) })
}

fn replace(span: &Span, output: &mut Vec<u8>) {
    output.push(b'<');
    output.extend_from_slice(rule(span.id).placeholder.as_bytes());
    output.push(b'>');
}

fn collect_errors(buffer: &[u8], mut spans: Vec<Span>) -> Vec<Typo> {
    spans.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
    let mut cursor = 0;
    spans
        .into_iter()
        .filter(|span| {
            if span.start < cursor {
                return false;
            }
            cursor = span.end;
            true
        })
        .map(|span| Typo {
            typo: String::from_utf8_lossy(&buffer[span.start..span.end]).into_owned(),
            corrections: vec![rule(span.id).placeholder.to_owned()],
        })
        .collect()
}

fn rule(id: u32) -> &'static RuleMetadata {
    &RULES[id as usize]
}
