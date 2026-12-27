#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

#[cfg(target_os = "macos")]
use macos::Model;
#[cfg(not(target_os = "macos"))]
use other::Model;

pub(in crate::tts::engine::paradee) mod models;
