use crate::os::linux::fs::monitor::ProtectedCreateMonitor;
use crate::os::linux::fs::{
    SyntheticMountTarget, cleanup_synthetic_mount_targets, register_synthetic_mount_targets,
};
use anyhow::{Context, Result, bail};
use std::ffi::OsString;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

static BWRAP_CHILD_PID: AtomicI32 = AtomicI32::new(0);

const FORWARDED_SIGNALS: &[libc::c_int] =
    &[libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGTERM, libc::SIGUSR1, libc::SIGUSR2];

pub(in crate::os::linux) async fn bwrap_exec(
    args: &[String],
    cwd: &Path,
    timeout_secs: Option<u64>,
    environment: Option<&[(OsString, OsString)]>,
    preserved_files: &[File],
    protected_targets: &[PathBuf],
    synthetic_targets: &[SyntheticMountTarget],
) -> Result<Output> {
    let needs_monitor = !protected_targets.is_empty()
        || !preserved_files.is_empty()
        || !synthetic_targets.is_empty();

    if !needs_monitor {
        let mut process = build_command(args, cwd, environment);
        return await_with_timeout(process.output(), timeout_secs).await;
    }

    let monitor = ProtectedCreateMonitor::start(protected_targets);
    let registrations = if synthetic_targets.is_empty() {
        Vec::new()
    } else {
        register_synthetic_mount_targets(synthetic_targets)
    };

    let mut process = build_command(args, cwd, environment);
    apply_preserved_fds(&mut process, preserved_files);

    let mut child = process.spawn().context("failed to spawn bwrap")?;
    let pid = child.id().map(|id| id as i32).unwrap_or(0);
    BWRAP_CHILD_PID.store(pid, Ordering::SeqCst);
    install_signal_forwarders();

    let output = await_child(child, timeout_secs).await;

    BWRAP_CHILD_PID.store(0, Ordering::SeqCst);
    reset_signal_handlers();

    if !registrations.is_empty() {
        cleanup_synthetic_mount_targets(&registrations);
    }
    check_policy_violation(monitor, &output)?;
    output
}

fn apply_preserved_fds(process: &mut Command, preserved_files: &[File]) {
    if preserved_files.is_empty() {
        return;
    }
    let fds: Vec<i32> = preserved_files.iter().map(|f| f.as_raw_fd()).collect();
    unsafe {
        process.pre_exec(move || {
            for &fd in &fds {
                let flags = libc::fcntl(fd, libc::F_GETFD);
                if flags >= 0 {
                    libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC);
                }
            }
            Ok(())
        });
    }
}

async fn await_child(child: tokio::process::Child, timeout_secs: Option<u64>) -> Result<Output> {
    match timeout_secs {
        Some(secs) => match timeout(Duration::from_secs(secs), child.wait_with_output()).await {
            Ok(result) => result.context("bwrap failed"),
            Err(_) => {
                let kill_pid = BWRAP_CHILD_PID.load(Ordering::SeqCst);
                if kill_pid > 0 {
                    unsafe { libc::kill(kill_pid, libc::SIGKILL) };
                }
                bail!("bwrap timed out");
            }
        },
        None => child.wait_with_output().await.context("bwrap failed"),
    }
}

fn check_policy_violation(
    monitor: Option<ProtectedCreateMonitor>,
    output: &Result<Output>,
) -> Result<()> {
    if let Some(m) = monitor {
        if m.stop() {
            if let Ok(out) = output {
                if out.status.success() {
                    bail!("sandbox policy violation: protected path was created during execution");
                }
            }
        }
    }
    Ok(())
}

fn build_command(
    args: &[String],
    cwd: &Path,
    environment: Option<&[(OsString, OsString)]>,
) -> Command {
    let mut cmd = Command::new("bwrap");
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    cmd.env_clear();
    if let Some(env) = environment {
        cmd.envs(env.iter().map(|(k, v)| (k, v)));
    }
    cmd
}

async fn await_with_timeout(
    output: impl std::future::Future<Output = std::io::Result<Output>>,
    timeout_secs: Option<u64>,
) -> Result<Output> {
    match timeout_secs {
        Some(secs) => timeout(Duration::from_secs(secs), output)
            .await
            .context("bwrap timed out")?
            .context("bwrap failed"),
        None => output.await.context("bwrap failed"),
    }
}

fn install_signal_forwarders() {
    for &signal in FORWARDED_SIGNALS {
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = forward_signal_handler as *const () as libc::sighandler_t;
            libc::sigemptyset(&mut action.sa_mask);
            action.sa_flags = libc::SA_RESTART;
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

fn reset_signal_handlers() {
    for &signal in FORWARDED_SIGNALS {
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
        }
    }
}

extern "C" fn forward_signal_handler(signal: libc::c_int) {
    let pid = BWRAP_CHILD_PID.load(Ordering::SeqCst);
    if pid > 0 {
        unsafe {
            libc::kill(-pid, signal);
            libc::kill(pid, signal);
        }
    }
}
