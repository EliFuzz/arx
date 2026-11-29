use crate::ExecOutput;
use crate::config::SandboxConfig;
use anyhow::Result;
use std::path::PathBuf;

pub(crate) async fn sandbox_exec(
    config: &SandboxConfig,
    cwd: PathBuf,
    command: &str,
) -> Result<ExecOutput> {
    #[cfg(target_os = "macos")]
    return crate::os::macos::sandbox_exec_macos(config, cwd, command).await;

    #[cfg(target_os = "linux")]
    return crate::os::linux::sandbox_exec_linux(config, cwd, command).await;

    #[cfg(target_os = "windows")]
    {
        let _ = (config, cwd, command);
        return Err(anyhow::anyhow!("sandbox execution is unsupported on this OS"));
    }
}
