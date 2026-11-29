#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(unix)]
mod unix;

mod sandbox_exec;

pub(crate) use sandbox_exec::sandbox_exec;
