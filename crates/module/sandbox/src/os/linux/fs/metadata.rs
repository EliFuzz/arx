use crate::os::linux::fs::bwrap_args::BwrapArgs;
use crate::os::linux::fs::symlink::{canonical_target_if_symlinked, is_within};
use anyhow::Result;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const PROTECTED_METADATA_NAMES: &[&str] = &[".git", ".agents", ".codex"];

pub(in crate::os::linux::fs) fn apply_metadata_protections(
    bwrap: &mut BwrapArgs,
    writable_roots: &[PathBuf],
    allowed_write_paths: &[PathBuf],
    _cwd: &Path,
) -> Result<()> {
    for root in writable_roots {
        let mount_root = canonical_target_if_symlinked(root).unwrap_or_else(|| root.clone());

        for name in PROTECTED_METADATA_NAMES {
            if should_leave_missing_git_for_parent_repo_discovery(&mount_root, name) {
                continue;
            }
            let path = root.join(name);
            let mount_path = mount_root.join(name);

            if mount_path.exists() {
                let s = mount_path.to_string_lossy().into_owned();
                bwrap.args.extend(["--ro-bind".into(), s.clone(), s]);
            } else if is_within(root, allowed_write_paths) {
                bwrap.protected_targets.push(path);
            }
        }
    }
    Ok(())
}

fn should_leave_missing_git_for_parent_repo_discovery(mount_root: &Path, name: &str) -> bool {
    let path = mount_root.join(name);
    name == ".git"
        && matches!(
            path.symlink_metadata(),
            Err(err) if err.kind() == io::ErrorKind::NotFound
        )
        && mount_root.ancestors().skip(1).any(ancestor_has_git_metadata)
}

fn ancestor_has_git_metadata(ancestor: &Path) -> bool {
    let git_path = ancestor.join(".git");
    let Ok(metadata) = git_path.symlink_metadata() else {
        return false;
    };
    if metadata.is_dir() {
        return git_path.join("HEAD").symlink_metadata().is_ok();
    }
    if metadata.is_file() {
        return fs::read_to_string(git_path)
            .is_ok_and(|contents| contents.trim_start().starts_with("gitdir:"));
    }
    false
}
