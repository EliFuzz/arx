use std::process::Command;
use std::sync::OnceLock;

pub(in crate::os::linux::fs) fn probe_proc_mount_support() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| {
        let result = Command::new("bwrap")
            .args([
                "--tmpfs",
                "/",
                "--proc",
                "/proc",
                "--unshare-user",
                "--unshare-pid",
                "--dev",
                "/dev",
                "--",
                "/bin/true",
            ])
            .output();
        match result {
            Ok(output) => !is_proc_mount_failure(&String::from_utf8_lossy(&output.stderr)),
            Err(_) => false,
        }
    })
}

pub(in crate::os::linux) fn probe_userns_support() {
    static WARNED: OnceLock<bool> = OnceLock::new();
    WARNED.get_or_init(|| {
        let result = Command::new("bwrap")
            .args(["--tmpfs", "/", "--unshare-user", "--dev", "/dev", "--", "/bin/true"])
            .output();
        match result {
            Ok(output) if !output.status.success() => {
                eprintln!(
                    "sandbox: warning: user namespace (--unshare-user) unsupported; \
                     sandbox may have reduced isolation"
                );
                true
            }
            Err(_) => {
                eprintln!(
                    "sandbox: warning: unable to probe user namespace support; \
                     sandbox may have reduced isolation"
                );
                true
            }
            _ => false,
        }
    });
}

fn is_proc_mount_failure(stderr: &str) -> bool {
    stderr.contains("Can't mount proc")
        && stderr.contains("/newroot/proc")
        && (stderr.contains("Invalid argument")
            || stderr.contains("Operation not permitted")
            || stderr.contains("Permission denied"))
}
