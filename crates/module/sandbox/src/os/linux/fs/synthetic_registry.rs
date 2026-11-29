use crate::os::linux::fs::synthetic_target::{SyntheticMountTarget, SyntheticMountTargetKind};
use std::fs;
use std::fs::OpenOptions;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

pub(in crate::os::linux::fs) struct SyntheticMountTargetRegistration {
    target: SyntheticMountTarget,
    marker_file: PathBuf,
    marker_dir: PathBuf,
}

const MARKER_SYNTHETIC: &[u8] = b"synthetic\n";
const MARKER_EXISTING: &[u8] = b"existing\n";

pub(in crate::os::linux::fs) fn register_synthetic_mount_targets(
    targets: &[SyntheticMountTarget],
) -> Vec<SyntheticMountTargetRegistration> {
    with_registry_lock(|| {
        targets
            .iter()
            .map(|target| {
                let marker_dir = marker_dir_for(target.path());
                fs::create_dir_all(&marker_dir).unwrap_or_else(|err| {
                    panic!(
                        "failed to create synthetic bwrap mount marker directory {}: {err}",
                        marker_dir.display()
                    )
                });
                let target = if target.preserves_pre_existing_path()
                    && has_active_synthetic_owner(&marker_dir)
                {
                    match target.kind() {
                        SyntheticMountTargetKind::EmptyFile => {
                            SyntheticMountTarget::missing(target.path())
                        }
                        SyntheticMountTargetKind::EmptyDirectory => {
                            SyntheticMountTarget::missing_empty_directory(target.path())
                        }
                    }
                } else {
                    target.clone()
                };
                let marker_file = marker_dir.join(std::process::id().to_string());
                let contents = if target.preserves_pre_existing_path() {
                    MARKER_EXISTING
                } else {
                    MARKER_SYNTHETIC
                };
                fs::write(&marker_file, contents).unwrap_or_else(|err| {
                    panic!(
                        "failed to register synthetic bwrap mount target {}: {err}",
                        target.path().display()
                    )
                });
                SyntheticMountTargetRegistration { target, marker_file, marker_dir }
            })
            .collect()
    })
}

pub(in crate::os::linux::fs) fn cleanup_synthetic_mount_targets(
    targets: &[SyntheticMountTargetRegistration],
) {
    with_registry_lock(|| {
        for target in targets.iter().rev() {
            remove_ignoring(
                || fs::remove_file(&target.marker_file),
                &[std::io::ErrorKind::NotFound],
            );
        }
        for target in targets.iter().rev() {
            if has_active_process(&target.marker_dir, |_| true) {
                continue;
            }
            remove_target(&target.target);
            remove_ignoring(
                || fs::remove_dir(&target.marker_dir),
                &[std::io::ErrorKind::NotFound, std::io::ErrorKind::DirectoryNotEmpty],
            );
        }
    });
}

fn has_active_synthetic_owner(marker_dir: &Path) -> bool {
    has_active_process(marker_dir, |path| match fs::read(path) {
        Ok(contents) => contents == MARKER_SYNTHETIC,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
        Err(err) => panic!("failed to read synthetic bwrap mount marker {}: {err}", path.display()),
    })
}

fn has_active_process(marker_dir: &Path, matches: impl Fn(&Path) -> bool) -> bool {
    let entries = match fs::read_dir(marker_dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return false,
        Err(err) => panic!(
            "failed to read synthetic bwrap mount marker directory {}: {err}",
            marker_dir.display()
        ),
    };
    for entry in entries {
        let entry = entry.unwrap_or_else(|err| {
            panic!("failed to read synthetic bwrap mount marker in {}: {err}", marker_dir.display())
        });
        let path = entry.path();
        let Some(pid) =
            path.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<libc::pid_t>().ok())
        else {
            continue;
        };
        if !process_is_active(pid) {
            remove_ignoring(|| fs::remove_file(&path), &[std::io::ErrorKind::NotFound]);
            continue;
        }
        if matches(&path) {
            return true;
        }
    }
    false
}

fn remove_target(target: &SyntheticMountTarget) {
    let path = target.path();
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        Err(err) => {
            panic!("failed to inspect synthetic bwrap mount target {}: {err}", path.display())
        }
    };
    if !target.should_remove_after_bwrap(&metadata) {
        return;
    }
    let ignored: &[_] = match target.kind() {
        SyntheticMountTargetKind::EmptyFile => &[std::io::ErrorKind::NotFound],
        SyntheticMountTargetKind::EmptyDirectory => {
            &[std::io::ErrorKind::NotFound, std::io::ErrorKind::DirectoryNotEmpty]
        }
    };
    remove_ignoring(
        || match target.kind() {
            SyntheticMountTargetKind::EmptyFile => fs::remove_file(path),
            SyntheticMountTargetKind::EmptyDirectory => fs::remove_dir(path),
        },
        ignored,
    );
}

fn remove_ignoring(op: impl FnOnce() -> std::io::Result<()>, ignored: &[std::io::ErrorKind]) {
    if let Err(err) = op() {
        if !ignored.contains(&err.kind()) {
            panic!("unexpected fs error: {err}");
        }
    }
}

fn process_is_active(pid: libc::pid_t) -> bool {
    if unsafe { libc::kill(pid, 0) } == 0 {
        return true;
    }
    std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

fn with_registry_lock<T>(f: impl FnOnce() -> T) -> T {
    let root = registry_root();
    fs::create_dir_all(&root).unwrap_or_else(|err| {
        panic!("failed to create synthetic bwrap mount registry {}: {err}", root.display())
    });
    let lock_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("lock"))
        .unwrap_or_else(|err| panic!("failed to open synthetic bwrap mount registry lock: {err}"));
    if unsafe { libc::flock(lock_file.as_raw_fd(), libc::LOCK_EX) } < 0 {
        panic!(
            "failed to lock synthetic bwrap mount registry: {}",
            std::io::Error::last_os_error()
        );
    }
    let result = f();
    drop(lock_file);
    result
}

fn marker_dir_for(path: &Path) -> PathBuf {
    registry_root().join(format!("{:016x}", hash_path(path)))
}

fn registry_root() -> PathBuf {
    let uid = unsafe { libc::geteuid() };
    std::env::temp_dir().join(format!("arx-bwrap-synthetic-mount-targets-{uid}"))
}

fn hash_path(path: &Path) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in path.as_os_str().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
