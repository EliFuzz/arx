#[cfg(feature = "gen")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(not(feature = "gen"))]
include!("bindings.rs");
