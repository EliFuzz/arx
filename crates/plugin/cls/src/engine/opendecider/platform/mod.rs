#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(target_os = "macos"))]
mod other;

#[cfg(target_os = "macos")]
pub(in crate::engine::opendecider) use macos::Model;
#[cfg(not(target_os = "macos"))]
pub(in crate::engine::opendecider) use other::Model;
