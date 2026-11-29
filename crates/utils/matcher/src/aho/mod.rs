mod api;

pub use aho_corasick::{AhoCorasick, AhoCorasickKind, MatchKind, StartKind};
pub use api::{AhoMatch, build, find_all, find_exact, stream_replace_all};
