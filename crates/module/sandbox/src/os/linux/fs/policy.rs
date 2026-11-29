use crate::config::{FilesystemConfig, FilesystemConfigItem};
use crate::os::unix::fs::path::{is_symlink_outside_boundary, normalize_paths_with_boundary};
use anyhow::Result;
use std::path::Path;

pub(in crate::os::linux) async fn build_allow(
    filesystem: Option<&FilesystemConfig>,
    cwd: &Path,
) -> Result<Option<Vec<FilesystemConfigItem>>> {
    normalize_paths_with_boundary(
        filesystem.and_then(|fs| fs.allow.as_deref()),
        cwd,
        is_symlink_outside_boundary,
    )
    .await
}
