use std::path::{Path, PathBuf};

use anyhow::Result;
use utils_io::{escape_line_breaks, process_run};

use crate::variant::{VersionManagerIssue, get_version_manager_config};

pub struct VersionManagerOutput {
    pub issues: Vec<VersionManagerIssue>,
}

pub async fn manage_versions(path: PathBuf, fix: bool) -> Result<Option<VersionManagerOutput>> {
    let found = path
        .file_name()
        .and_then(|file_name| file_name.to_str())
        .and_then(get_version_manager_config)
        .or_else(|| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .and_then(get_version_manager_config)
        });
    let Some(manager) = found else {
        return Ok(None);
    };
    let work_dir =
        path.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let args = match (fix, manager.update_args) {
        (true, Some(args)) => args,
        _ => manager.check_args,
    };
    let out = process_run(manager.cmd, args.iter().copied(), Some(work_dir)).await?;
    let mut issues = Vec::new();
    let stdout = out.stdout.trim();
    if !stdout.is_empty() {
        issues.extend((manager.parse)(stdout)?);
    }
    let stderr = out.stderr.trim();
    if !stderr.is_empty() {
        issues.extend((manager.parse)(stderr)?);
    }
    if issues.is_empty() {
        return Ok(None);
    }
    let message = format!(
        "Warning: Required Version Update![{}]{}",
        path.display(),
        escape_line_breaks(
            issues.into_iter().map(|issue| issue.message).collect::<Vec<_>>().join(";")
        )
    );
    let issues = vec![VersionManagerIssue { message }];
    Ok(Some(VersionManagerOutput { issues }))
}
