use crate::ExecOutput;
use crate::config::SandboxConfig;
use crate::os::linux::fs::{
    bpf_to_inheritable_fd, build_allow, build_bwrap_argv, build_seccomp_bpf, bwrap_exec,
    probe_userns_support,
};
use crate::os::unix::environment::capture_environment;
use anyhow::Result;
use std::path::PathBuf;

pub(in crate::os) async fn sandbox_exec_linux(
    config: &SandboxConfig,
    cwd: PathBuf,
    command: &str,
) -> Result<ExecOutput> {
    probe_userns_support();
    let environment = capture_environment(config.environment.as_ref())?;
    let allow = build_allow(config.filesystem.as_ref(), &cwd).await?;
    let shell_command = vec!["/bin/sh".into(), "-c".into(), command.into()];
    let bpf = build_seccomp_bpf()?;
    let seccomp_fd = bpf_to_inheritable_fd(&bpf)?;
    let bwrap = build_bwrap_argv(allow.as_deref(), &cwd, &shell_command, seccomp_fd)?;
    let output = bwrap_exec(
        &bwrap.args,
        &cwd,
        config.filesystem.as_ref().map(|f| f.timeout),
        environment.as_deref(),
        &bwrap.preserved_files,
        &bwrap.protected_targets,
        &bwrap.synthetic_targets,
    )
    .await?;
    let success = output.status.success();
    Ok(ExecOutput {
        success,
        message: String::from_utf8_lossy(if success { &output.stdout } else { &output.stderr })
            .into_owned(),
    })
}
