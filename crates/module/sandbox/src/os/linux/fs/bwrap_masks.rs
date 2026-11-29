use crate::os::linux::fs::BwrapArgs;
use crate::os::linux::fs::SyntheticMountTarget;
use crate::os::linux::fs::mount::recreate_mount_target_parents;
use crate::os::linux::fs::symlink::{
    find_first_non_existent_component, first_writable_symlink_component, is_within,
};
use anyhow::{Result, bail};
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

pub(in crate::os::linux::fs) fn apply_ancestor_masks(
    bwrap: &mut BwrapArgs,
    deny_masks: &[PathBuf],
    awp: &[PathBuf],
) {
    deny_masks
        .iter()
        .filter(|m| !is_within(m, awp) && awp.iter().any(|r| r.starts_with(m)))
        .for_each(|mask| {
            let s = mask.to_string_lossy().into_owned();
            bwrap.args.extend(["--perms".into(), "111".into(), "--tmpfs".into(), s.clone()]);
            recreate_descendants(&mut bwrap.args, mask, awp);
            bwrap.args.extend(["--remount-ro".into(), s]);
        });
}

pub(in crate::os::linux::fs) fn apply_writable_binds(
    args: &mut Vec<String>,
    roots: &[PathBuf],
    deny_masks: &[PathBuf],
    push_bind: fn(&mut Vec<String>, &str, String),
) {
    use crate::os::linux::fs::symlink::canonical_target_if_symlinked;

    for root in roots.iter().filter(|r| r.exists()) {
        if let Some(a) =
            deny_masks.iter().filter(|m| root.starts_with(m)).max_by_key(|m| m.components().count())
        {
            recreate_mount_target_parents(args, root, a);
        }
        let mount = canonical_target_if_symlinked(root).unwrap_or_else(|| root.clone());
        push_bind(args, "--bind", mount.to_string_lossy().into_owned());
    }
}

pub(in crate::os::linux::fs) fn apply_nested_and_rootless_masks(
    bwrap: &mut BwrapArgs,
    deny_masks: &[PathBuf],
    awp: &[PathBuf],
) -> Result<()> {
    let iter = deny_masks.iter().filter(|m| is_within(m, awp)).chain(
        deny_masks.iter().filter(|m| awp.iter().all(|r| !m.starts_with(r) && !r.starts_with(m))),
    );
    for mask in iter {
        if let Some(s) = first_writable_symlink_component(mask, awp) {
            bail!(
                "cannot enforce deny-read {} — crosses writable symlink {}",
                mask.display(),
                s.display()
            );
        }
        if !mask.exists() {
            if let Some(missing) = find_first_non_existent_component(mask) {
                if is_within(&missing, awp) {
                    append_missing_read_only_subpath_args(bwrap, &missing)?;
                }
            }
            continue;
        }
        if mask.is_dir() {
            let descendants: Vec<PathBuf> =
                awp.iter().filter(|w| *w != mask && w.starts_with(mask)).cloned().collect();
            let perms = if descendants.is_empty() { "000" } else { "111" };
            let s = mask.to_string_lossy().into_owned();
            bwrap.args.extend(["--perms".into(), perms.into(), "--tmpfs".into(), s.clone()]);
            recreate_descendants(&mut bwrap.args, mask, &descendants);
            bwrap.args.extend(["--remount-ro".into(), s]);
        } else {
            append_missing_empty_file_bind_data_args(bwrap, mask)?;
        }
    }
    Ok(())
}

fn append_missing_read_only_subpath_args(bwrap: &mut BwrapArgs, path: &Path) -> Result<()> {
    let is_metadata = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| matches!(n, ".git" | ".agents" | ".codex"));
    if is_metadata {
        append_empty_dir_mask(&mut bwrap.args, path);
        bwrap.synthetic_targets.push(SyntheticMountTarget::missing_empty_directory(path));
        return Ok(());
    }
    append_missing_empty_file_bind_data_args(bwrap, path)
}

fn append_missing_empty_file_bind_data_args(bwrap: &mut BwrapArgs, path: &Path) -> Result<()> {
    append_file_mask(bwrap, path)?;
    bwrap.synthetic_targets.push(SyntheticMountTarget::missing(path));
    Ok(())
}

fn append_file_mask(bwrap: &mut BwrapArgs, path: &Path) -> Result<()> {
    if bwrap.preserved_files.is_empty() {
        bwrap.preserved_files.push(File::open("/dev/null")?);
    }
    let fd = bwrap.preserved_files[0].as_raw_fd().to_string();
    bwrap.args.extend(["--ro-bind-data".into(), fd, path.to_string_lossy().into_owned()]);
    Ok(())
}

fn append_empty_dir_mask(args: &mut Vec<String>, path: &Path) {
    let s = path.to_string_lossy().into_owned();
    args.extend([
        "--perms".into(),
        "555".into(),
        "--tmpfs".into(),
        s.clone(),
        "--remount-ro".into(),
        s,
    ]);
}

fn recreate_descendants(args: &mut Vec<String>, anchor: &Path, awp: &[PathBuf]) {
    let mut d: Vec<&Path> = awp
        .iter()
        .filter(|w| w.as_path() != anchor && w.starts_with(anchor))
        .map(PathBuf::as_path)
        .collect();
    d.sort_by_key(|p| p.components().count());
    for path in d {
        recreate_mount_target_parents(args, path, anchor);
    }
}
