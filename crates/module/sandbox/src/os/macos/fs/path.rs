use crate::config::FilesystemConfigItem;
use crate::os::unix::fs::path::normalize_paths_with_boundary;
use std::path::Path;

pub(in crate::os::macos::fs) async fn normalize_paths(
    items: Option<&[FilesystemConfigItem]>,
    cwd: &Path,
) -> anyhow::Result<Option<Vec<FilesystemConfigItem>>> {
    normalize_paths_with_boundary(items, cwd, is_symlink_outside_boundary).await
}

fn is_symlink_outside_boundary(original: &Path, resolved: &Path) -> bool {
    if resolved == original || resolved.starts_with(original) {
        return false;
    }
    let original = original.to_string_lossy();
    if (original.starts_with("/tmp/") || original.starts_with("/var/"))
        && resolved == Path::new(&format!("/private{original}"))
    {
        return false;
    }
    true
}
