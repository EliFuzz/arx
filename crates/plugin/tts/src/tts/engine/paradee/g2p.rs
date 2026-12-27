use crate::tts::engine::paradee::locale::Locale;
use crate::tts::engine::paradee::numbers::read_digits;
use crate::tts::engine::paradee::platform::models::{Models, Tensor};
use serde::Deserialize;
use serde_json::{from_value, to_value};
use std::collections::HashMap;
use std::error::Error;
use std::mem::{replace, take};
use std::str::from_utf8;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization as _;

#[derive(Deserialize)]
pub struct G2p {
    vocab: Symbols,
    numbers: HashMap<Locale, HashMap<String, String>>,
    lexicon: HashMap<Locale, WordList>,
}

#[derive(Deserialize)]
struct Symbols {
    #[serde(rename = "in")]
    inputs: Vec<String>,
    #[serde(rename = "out")]
    outputs: Vec<String>,
}

#[derive(Deserialize)]
struct WordList {
    #[serde(rename = "w")]
    words: HashMap<String, String>,
    #[serde(rename = "c")]
    in_context: HashMap<String, String>,
}

fn locale_name(locale: Locale) -> Result<String, Box<dyn Error + Send + Sync>> {
    Ok(to_value(locale).and_then(from_value)?)
}

fn is_edge(c: char) -> bool {
    !matches!(
        get_general_category(c),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
            | GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
            | GeneralCategory::DecimalNumber
            | GeneralCategory::LetterNumber
            | GeneralCategory::OtherNumber
    )
}

struct Word<'a> {
    lead: &'a str,
    core: &'a str,
    trail: &'a str,
}

fn context(letter: Option<char>) -> String {
    letter.unwrap_or('#').to_lowercase().collect()
}

impl G2p {
    pub fn lowercase_english(&mut self) {
        for locale in [Locale::EnUs, Locale::EnGb] {
            let Some(list) = self.lexicon.get_mut(&locale) else {
                continue;
            };
            let mut entries: Vec<(String, String)> = take(&mut list.words).into_iter().collect();
            entries.sort_unstable_by_key(|(word, _)| {
                (word.chars().any(char::is_uppercase), word.clone())
            });
            for (word, phonemes) in entries {
                list.words.entry(word.to_lowercase()).or_insert(phonemes);
            }
        }
    }

    pub fn phonemize(
        &self,
        text: &str,
        locale: Locale,
        models: &Models,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        let percent = match locale {
            Locale::HiIn => " प्रतिशत",
            Locale::FrFr => " pour cent",
            Locale::EsEs => " por ciento",
            Locale::EnUs | Locale::EnGb => "%",
        };
        let normalized: Vec<char> = text
            .nfc()
            .filter(|c| !matches!(c, '\u{200B}'..='\u{200D}' | '\u{FEFF}'))
            .map(|c| match c {
                '०'..='९' => char::from(b'0' + (u32::from(c) - u32::from('०')) as u8),
                '«' => '“',
                '»' => '”',
                _ => c,
            })
            .collect();
        let digit = |index: usize| normalized.get(index).is_some_and(char::is_ascii_digit);
        let mut prepared = String::with_capacity(text.len());
        for (index, &c) in normalized.iter().enumerate() {
            let grouping = locale == Locale::FrFr
                && matches!(c, ' ' | '\u{A0}' | '\u{202F}')
                && index > 0
                && digit(index - 1)
                && (1..=3).all(|offset| digit(index + offset))
                && !normalized.get(index + 4).is_some_and(|c| c.is_alphanumeric() || *c == '_');
            if grouping {
                continue;
            }
            let percent_sign = c == '%'
                && index > 0
                && (digit(index - 1)
                    || (index > 1 && digit(index - 2) && normalized[index - 1].is_whitespace()));
            if percent_sign {
                prepared.truncate(prepared.trim_end().len());
                prepared.push_str(percent);
                continue;
            }
            prepared.push(c);
            if matches!(c, '।' | '॥') {
                prepared.push(' ');
            }
        }
        let words: Vec<Word> = prepared
            .split_whitespace()
            .map(|piece| {
                let start = piece.len() - piece.trim_start_matches(is_edge).len();
                let core = Some(piece[start..].trim_end_matches(is_edge))
                    .filter(|core| core.contains(char::is_alphanumeric))
                    .unwrap_or_default();
                Word { lead: &piece[..start], core, trail: &piece[start + core.len()..] }
            })
            .collect();
        let empty = HashMap::new();
        let table = self.numbers.get(&locale).unwrap_or(&empty);
        let mut spoken = Vec::with_capacity(words.len());
        for (index, word) in words.iter().enumerate() {
            if word.core.is_empty() {
                spoken.push([word.lead, word.trail].concat());
                continue;
            }
            let previous = words[..index]
                .last()
                .filter(|previous| word.lead.is_empty() && previous.trail.is_empty())
                .and_then(|previous| previous.core.chars().last());
            let next = words
                .get(index + 1)
                .filter(|next| word.trail.is_empty() && next.lead.is_empty())
                .and_then(|next| next.core.chars().next());
            let (before, after) = (context(previous), context(next));
            let parts: Vec<&str> = word
                .core
                .as_bytes()
                .chunk_by(|left, right| left.is_ascii_digit() == right.is_ascii_digit())
                .filter_map(|run| from_utf8(run).ok())
                .map(|run| run.trim_matches(['-', '.', ',', '/', ':']))
                .filter(|run| run.contains(char::is_alphanumeric))
                .collect();
            let mut phonemes = Vec::with_capacity(parts.len());
            for &part in &parts {
                let before = Some(before.as_str()).filter(|_| part == parts[0]).unwrap_or("#");
                let after =
                    Some(after.as_str()).filter(|_| part == parts[parts.len() - 1]).unwrap_or("#");
                phonemes.push(match part.chars().next() {
                    Some('0'..='9') => read_digits(part, locale, table, before),
                    _ => self.word(part, before, after, locale, models)?,
                });
            }
            spoken.push([word.lead, &phonemes.join(" "), word.trail].concat());
        }
        Ok(spoken.join(" ").replace('-', ""))
    }

    pub fn english_word(
        &self,
        word: &str,
        locale: Locale,
        models: &Models,
    ) -> Result<Option<String>, Box<dyn Error + Send + Sync>> {
        let core = word.trim_matches(['-', '.', ',', '/', ':', '\'']);
        if word.contains(char::is_numeric) || !core.contains(char::is_alphanumeric) {
            return Ok(None);
        }
        match self.lexicon.get(&locale).and_then(|list| list.words.get(core)) {
            Some(phonemes) => Ok(Some(phonemes.clone())),
            None => self.predict(core, "#", "#", locale, models).map(Some),
        }
    }

    fn word(
        &self,
        word: &str,
        before: &str,
        after: &str,
        locale: Locale,
        models: &Models,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        let listed = self.lexicon.get(&locale).and_then(|list| {
            list.in_context
                .get(&[word, before, after].join("\t"))
                .filter(|phonemes| !phonemes.is_empty())
                .or_else(|| list.words.get(word))
        });
        match listed {
            Some(phonemes) => Ok(phonemes.clone()),
            None => self.predict(word, before, after, locale, models),
        }
    }

    fn predict(
        &self,
        word: &str,
        before: &str,
        after: &str,
        locale: Locale,
        models: &Models,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        let symbol = |name: &str| {
            let find = |name: &str| self.vocab.inputs.iter().position(|input| input == name);
            find(name).or_else(|| find("<unk>")).unwrap_or_default() as i32
        };
        let tag = format!("<{}>", locale_name(locale)?);
        let mut row = vec![symbol(&tag), symbol(before), symbol("<s1>")];
        row.extend(
            word.to_lowercase().chars().take(60).map(|c| symbol(c.encode_utf8(&mut [0; 4]))),
        );
        row.extend([symbol("<s2>"), symbol(after)]);
        let shape = [1, row.len()];
        let pad = vec![0; row.len()];
        let mut steps = Vec::new();
        models.symbols.predict(
            &[("chars", &shape, Tensor::Int32(&row)), ("pad", &shape, Tensor::Int32(&pad))],
            ("best", Tensor::Int32(&mut steps)),
        )?;
        let mut previous = 0;
        Ok(steps
            .into_iter()
            .filter(|&step| replace(&mut previous, step) != step && step != 0)
            .filter_map(|step| self.vocab.outputs.get(step as usize).map(String::as_str))
            .collect())
    }
}
