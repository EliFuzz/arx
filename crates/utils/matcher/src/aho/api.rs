use aho_corasick::{AhoCorasick, AhoCorasickKind, Anchored, Input, MatchKind, StartKind};
use std::io::{Error, Read, Result, Write};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AhoMatch {
    pub pattern: usize,
    pub start: usize,
    pub end: usize,
}

pub fn build<P>(
    patterns: &[P],
    kind: Option<AhoCorasickKind>,
    match_kind: MatchKind,
    start_kind: StartKind,
    ascii_case_insensitive: bool,
) -> Result<AhoCorasick>
where
    P: AsRef<[u8]>,
{
    AhoCorasick::builder()
        .kind(kind)
        .match_kind(match_kind)
        .start_kind(start_kind)
        .ascii_case_insensitive(ascii_case_insensitive)
        .build(patterns)
        .map_err(Error::other)
}

pub fn find_exact(automaton: &AhoCorasick, input: &[u8]) -> Option<usize> {
    let found = automaton.try_find(Input::new(input).anchored(Anchored::Yes)).ok()??;
    (found.end() == input.len()).then(|| found.pattern().as_usize())
}

pub fn find_all(automaton: &AhoCorasick, input: &[u8]) -> Option<Vec<AhoMatch>> {
    let matches: Vec<AhoMatch> = automaton
        .find_iter(input)
        .map(|m| AhoMatch { pattern: m.pattern().as_usize(), start: m.start(), end: m.end() })
        .collect();
    match matches.is_empty() {
        true => None,
        false => Some(matches),
    }
}

pub fn stream_replace_all<R, W, B>(
    automaton: &AhoCorasick,
    reader: R,
    writer: W,
    replacements: &[B],
) -> Result<()>
where
    R: Read,
    W: Write,
    B: AsRef<[u8]>,
{
    automaton.try_stream_replace_all(reader, writer, replacements)
}
