#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

#[cfg(target_os = "macos")]
pub(in crate::asr::asr_engine::phonon_nano) use macos::PhononNanoRuntime;
#[cfg(not(target_os = "macos"))]
pub(in crate::asr::asr_engine::phonon_nano) use other::PhononNanoRuntime;
