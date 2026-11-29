#[cfg(feature = "aho")]
pub mod aho;

#[cfg(feature = "vscan")]
pub mod vectorscan;

#[cfg(feature = "aho")]
pub use aho::{
    AhoCorasick, AhoCorasickKind, AhoMatch, MatchKind, StartKind, build, find_all, find_exact,
    stream_replace_all,
};

#[cfg(feature = "vscan")]
pub use vectorscan::{Database, EngineReport, Match, scan_with_engines};
