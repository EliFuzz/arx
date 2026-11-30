use crate::vectorscan::runtime::database::Match;
use crate::vectorscan::runtime::span::Span;
use regex::bytes::{Regex, RegexBuilder};
use std::sync::OnceLock;

pub struct Locator {
    patterns: &'static [&'static str],
    cache: Box<[OnceLock<Regex>]>,
}

impl Locator {
    pub fn new(patterns: &'static [&'static str]) -> Self {
        let cache = (0..patterns.len()).map(|_| OnceLock::new()).collect();
        Self { patterns, cache }
    }

    pub fn locate(&self, id: u32, input: &[u8], to: usize) -> Option<(usize, usize)> {
        let index = id as usize;
        let pattern = self.patterns.get(index)?;
        let regex = self.cache.get(index)?.get_or_init(|| {
            RegexBuilder::new(pattern).unicode(false).build().expect("invalid regex pattern")
        });
        let window_end = to.min(input.len());
        regex
            .find_iter(&input[..window_end])
            .map(|m| (m.start(), m.end()))
            .filter(|(_, end)| *end == to)
            .last()
            .filter(|(start, end)| !splits_word(input, *start) && !splits_word(input, *end))
    }

    pub fn resolve(&self, input: &[u8], matches: &[Match]) -> Vec<Span> {
        matches
            .iter()
            .filter_map(|m| {
                self.locate(m.id, input, m.to as usize).map(|(start, end)| Span {
                    id: m.id,
                    start,
                    end,
                })
            })
            .collect()
    }
}

fn splits_word(input: &[u8], position: usize) -> bool {
    position > 0
        && position < input.len()
        && is_word_byte(input[position - 1])
        && is_word_byte(input[position])
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
