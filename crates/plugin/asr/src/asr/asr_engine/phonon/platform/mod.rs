#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

#[cfg(target_os = "macos")]
pub(in crate::asr::asr_engine) use macos::create_engine;
#[cfg(not(target_os = "macos"))]
pub(in crate::asr::asr_engine) use other::create_engine;
