use crate::types::{InsensitiveStr, OrderedMap};
use core::ops::RangeInclusive;
use unicase::UniCase;
use utils_matcher::{AhoCorasick, AhoCorasickKind, MatchKind, StartKind, build, find_exact};

pub struct DfaDict<V: 'static> {
    automaton: AhoCorasick,
    pattern_values: &'static [V],
    unicode: &'static OrderedMap<InsensitiveStr<'static>, V>,
    range: RangeInclusive<usize>,
}

impl<V> DfaDict<V> {
    pub fn new(
        needles: &[&[u8]],
        pattern_values: &'static [V],
        unicode: &'static OrderedMap<InsensitiveStr<'static>, V>,
        range: RangeInclusive<usize>,
    ) -> Self {
        let automaton = build(
            needles,
            Some(AhoCorasickKind::DFA),
            MatchKind::LeftmostLongest,
            StartKind::Anchored,
            true,
        )
        .expect("valid DFA construction");
        Self { automaton, pattern_values, unicode, range }
    }

    #[inline]
    pub fn find(&self, word: &UniCase<&str>) -> Option<&'static V> {
        if !self.range.contains(&word.len()) {
            return None;
        }
        if word.into_inner().is_ascii() {
            self.find_ascii(word.into_inner())
        } else {
            self.unicode.find(word)
        }
    }

    fn find_ascii(&self, word: &str) -> Option<&'static V> {
        let pattern = find_exact(&self.automaton, word.as_bytes())?;
        self.pattern_values.get(pattern)
    }
}
