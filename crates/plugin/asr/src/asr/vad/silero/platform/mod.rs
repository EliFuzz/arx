#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

#[cfg(target_os = "macos")]
pub(in crate::asr) use macos::load_vad;
#[cfg(not(target_os = "macos"))]
pub(in crate::asr) use other::load_vad;
