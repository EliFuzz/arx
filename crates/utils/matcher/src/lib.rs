#[cfg(feature = "aho")]
pub mod aho;

#[cfg(feature = "vscan")]
pub mod vectorscan;

#[cfg(feature = "aho")]
pub use aho::{AhoMatch, build, find_all, stream_replace_all};

#[cfg(feature = "vscan")]
pub use vectorscan::{Database, EngineReport, Match, scan_with_engines};
