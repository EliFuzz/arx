use crate::tts::engine::paradee::g2p::G2p;
use crate::tts::engine::paradee::locale::Locale;
use crate::tts::engine::paradee::platform::models::Models;
use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;
use unicode_general_category::{GeneralCategory, get_general_category};

#[derive(Deserialize)]
pub struct Lexicon {
    lower: HashMap<String, Vec<char>>,
    #[serde(rename = "caseSensitive")]
    case_sensitive: HashMap<String, Vec<char>>,
}

impl Lexicon {
    pub fn retain_vocab(&mut self, vocab: &HashMap<char, i32>) {
        for phonemes in self.lower.values_mut().chain(self.case_sensitive.values_mut()) {
            phonemes.retain(|c| vocab.contains_key(c));
        }
    }
}

pub struct Misaki<'a> {
    pub lexicon: &'a Lexicon,
    pub vocab: &'a HashMap<char, i32>,
    pub g2p: &'a G2p,
    pub models: &'a Models,
    pub locale: Locale,
}

fn add_clitic(mut stem: String, locale: Locale) -> String {
    stem.push_str(match stem.chars().last() {
        Some('p' | 't' | 'k' | 'f' | 'θ') => "s",
        Some('s' | 'z' | 'ʃ' | 'ʒ' | 'ʧ' | 'ʤ') if locale == Locale::EnGb => "ɪz",
        Some('s' | 'z' | 'ʃ' | 'ʒ' | 'ʧ' | 'ʤ') => "ᵻz",
        _ => "z",
    });
    stem
}

impl Misaki<'_> {
    pub fn phonemize(&self, text: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        let text = text.trim().replace(['\u{2019}', '\u{2018}', '\u{02BC}'], "'");
        let mut words = Vec::new();
        let mut start = None;
        let mut indexed = text.char_indices().peekable();
        while let Some((index, c)) = indexed.next() {
            let apostrophe = c == '\''
                && match start {
                    Some(_) => indexed.peek().is_some_and(|&(_, next)| next.is_alphanumeric()),
                    None => ["cause", "em", "til", "tis", "twas", "twere"].iter().any(|word| {
                        let rest = &text[index + 1..];
                        let end = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
                        rest[..end].eq_ignore_ascii_case(word)
                    }),
                };
            let word_character = c.is_alphanumeric()
                || c == '-'
                || matches!(
                    get_general_category(c),
                    GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark
                );
            if apostrophe || word_character {
                start.get_or_insert(index);
                continue;
            }
            words.extend(start.take().map(|from| &text[from..index]));
            if !c.is_whitespace() {
                words.push(&text[index..index + c.len_utf8()]);
            }
        }
        words.extend(start.map(|from| &text[from..]));
        let mut parts: Vec<String> = Vec::new();
        for token in words {
            let mut characters = token.chars();
            let punctuation =
                characters.next().filter(|c| characters.next().is_none() && !c.is_alphanumeric());
            let Some(punctuation) = punctuation else {
                parts.extend(self.resolve(token, true)?);
                continue;
            };
            if !self.vocab.contains_key(&punctuation) {
                continue;
            }
            match parts.last_mut() {
                Some(last) => last.push(punctuation),
                None => parts.push(punctuation.into()),
            }
        }
        Ok(parts.join(" "))
    }

    fn lookup(&self, word: &str, key: &str) -> Option<String> {
        self.lexicon
            .case_sensitive
            .get(word)
            .or_else(|| self.lexicon.case_sensitive.get(key))
            .or_else(|| self.lexicon.lower.get(&word.to_lowercase()))
            .or_else(|| self.lexicon.lower.get(key))
            .filter(|phonemes| !phonemes.is_empty())
            .map(|phonemes| phonemes.iter().collect())
    }

    fn spell(&self, word: &str) -> Option<String> {
        let letters: Option<Vec<String>> = word
            .chars()
            .map(|letter| {
                self.lexicon
                    .case_sensitive
                    .get(letter.encode_utf8(&mut [0; 4]) as &str)
                    .map(|phonemes| phonemes.iter().collect())
            })
            .collect();
        letters.map(|letters| letters.join(" "))
    }

    fn resolve(
        &self,
        word: &str,
        allow_fallback: bool,
    ) -> Result<Option<String>, Box<dyn Error + Send + Sync>> {
        let lowered = word.to_lowercase();
        let key: String = lowered.chars().filter(|&c| c.is_alphanumeric() || c == '\'').collect();
        let initialism =
            (2..=5).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_uppercase());
        let known = matches!(word, "AI" | "US")
            .then(|| self.spell(word))
            .flatten()
            .or_else(|| self.lookup(word, &key))
            .or_else(|| initialism.then(|| self.spell(word)).flatten());
        if known.is_some() {
            return Ok(known);
        }
        let stem = lowered
            .ends_with("'s")
            .then(|| &word[..word.len() - 2])
            .filter(|stem| !stem.is_empty() && !stem.ends_with('\''));
        if let Some(phonemes) = stem
            .filter(|_| word.contains('-'))
            .and_then(|stem| self.lookup(stem, &stem.to_lowercase()))
        {
            return Ok(Some(add_clitic(phonemes, self.locale)));
        }
        let pieces: Vec<&str> = word.split('-').filter(|piece| !piece.is_empty()).collect();
        if word.contains('-')
            && pieces.len() > 1
            && let Some(compound) = pieces
                .into_iter()
                .map(|piece| self.resolve(piece, allow_fallback))
                .collect::<Result<Option<Vec<String>>, _>>()?
        {
            return Ok(Some(compound.join(" ")));
        }
        if let Some(stem) = stem
            && let Some(phonemes) = self.resolve(stem, false)?
        {
            return Ok(Some(add_clitic(phonemes, self.locale)));
        }
        if !allow_fallback || key.is_empty() {
            return Ok(None);
        }
        Ok(self
            .g2p
            .english_word(&key, self.locale, self.models)?
            .filter(|phonemes| !phonemes.is_empty()))
    }
}
