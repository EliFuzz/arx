use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

use anyhow::{Context, Result};
use tokio::process::Command;

#[derive(Debug, Default)]
pub struct ProcessOutput {
    pub success: bool,
    pub message: String,
}

pub async fn process_run<C, I, S>(
    cmd: C,
    args: I,
    current_dir: Option<&Path>,
) -> Result<ProcessOutput>
where
    C: AsRef<OsStr>,
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let cmd = cmd.as_ref();
    let mut command = Command::new(cmd);
    command.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(dir) = current_dir {
        command.current_dir(dir);
    }
    let out = command
        .output()
        .await
        .with_context(|| format!("io error running {}", cmd.to_string_lossy()))?;
    let status = out.status.success();
    Ok(ProcessOutput {
        success: out.status.success(),
        message: String::from_utf8_lossy(if status { &out.stdout } else { &out.stderr })
            .into_owned()
            .trim()
            .to_owned(),
    })
}
