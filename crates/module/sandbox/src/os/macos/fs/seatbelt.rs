use anyhow::{Context, Result};
use std::ffi::OsString;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

pub(in crate::os::macos) async fn sbpl_exec(
    sbpl: &str,
    cwd: &Path,
    command: &str,
    timeout_secs: Option<u64>,
    environment: Option<&[(OsString, OsString)]>,
) -> Result<Output> {
    let mut process = Command::new("/usr/bin/sandbox-exec");
    process
        .arg("-p")
        .arg(sbpl)
        .arg("--")
        .arg("/bin/sh")
        .arg("-c")
        .arg("--")
        .arg(command)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    process.env_clear();
    if let Some(environment) = environment {
        process.envs(environment.iter().map(|(name, value)| (name, value)));
    }

    let output = process.output();
    if let Some(timeout_secs) = timeout_secs {
        return timeout(Duration::from_secs(timeout_secs), output)
            .await
            .context("sandbox-exec timed out")?
            .context("sandbox-exec failed");
    }

    output.await.context("sandbox-exec failed")
}
