use std::path::{Path, PathBuf};

pub(in crate::os::linux::fs) fn recreate_mount_target_parents(
    args: &mut Vec<String>,
    mount_target: &Path,
    anchor: &Path,
) {
    let target_dir = if mount_target.is_dir() {
        mount_target
    } else {
        match mount_target.parent() {
            Some(p) => p,
            None => return,
        }
    };
    let mut dirs: Vec<PathBuf> =
        target_dir.ancestors().take_while(|p| *p != anchor).map(Path::to_path_buf).collect();
    dirs.reverse();
    for dir in dirs {
        args.extend(["--dir".into(), dir.to_string_lossy().into_owned()]);
    }
}
