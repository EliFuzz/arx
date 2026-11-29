use crate::config::FilesystemConfigItem;
use crate::os::unix::fs::glob::split_glob;
use anyhow::{Context, Result, bail};
use std::env::var;
use std::path::{Path, PathBuf};
use tokio::fs::canonicalize;

pub(in crate::os) async fn normalize_paths_with_boundary(
    items: Option<&[FilesystemConfigItem]>,
    cwd: &Path,
    is_symlink_outside_boundary: fn(&Path, &Path) -> bool,
) -> Result<Option<Vec<FilesystemConfigItem>>> {
    let Some(items) = items else { return Ok(None) };
    let home = var("HOME").context("HOME not set")?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(normalize_item(item, cwd, &home, is_symlink_outside_boundary).await?);
    }
    Ok(Some(out))
}

pub(in crate::os) async fn resolve_path(path: &str, cwd: &Path, home: &str) -> PathBuf {
    let path = expand_path(path, cwd, home);
    canonicalize_base(&path, is_symlink_outside_boundary)
        .await
        .unwrap_or_else(|| PathBuf::from(path))
}

fn expand_path(path: &str, cwd: &Path, home: &str) -> String {
    let mut path = match path {
        "~" => home.to_owned(),
        path if path.starts_with("~/") => format!("{home}{}", &path[1..]),
        path => path.to_owned(),
    };
    if !Path::new(&path).is_absolute() {
        path = cwd.join(&path).to_string_lossy().into_owned();
    }
    path
}

pub(in crate::os) fn is_symlink_outside_boundary(original: &Path, resolved: &Path) -> bool {
    resolved != original && !resolved.starts_with(original)
}

async fn canonicalize_base(
    base: &str,
    is_symlink_outside_boundary: fn(&Path, &Path) -> bool,
) -> Option<PathBuf> {
    let original = Path::new(base);
    let resolved = canonicalize_prefix(base).await.ok()?;
    if is_symlink_outside_boundary(original, &resolved) {
        return None;
    }
    Some(resolved)
}

async fn normalize_item(
    item: &FilesystemConfigItem,
    cwd: &Path,
    home: &str,
    is_symlink_outside_boundary: fn(&Path, &Path) -> bool,
) -> Result<FilesystemConfigItem> {
    let path = expand_path(&item.path, cwd, home);
    let (base, suffix) = split_glob(&path);
    let Some(resolved) = canonicalize_base(base, is_symlink_outside_boundary).await else {
        return Ok(FilesystemConfigItem { path, access: item.access.clone() });
    };
    Ok(FilesystemConfigItem {
        path: format!("{}{}", resolved.display(), suffix),
        access: item.access.clone(),
    })
}

async fn canonicalize_prefix(path: &str) -> Result<PathBuf> {
    let path = Path::new(path);
    let mut missing = Vec::new();
    let mut existing = path;
    while !existing.exists() {
        let Some(parent) = existing.parent() else {
            bail!("path has no existing ancestor: {}", path.display())
        };
        let Some(name) = existing.file_name() else {
            bail!("path has no existing ancestor: {}", path.display())
        };
        missing.push(name.to_owned());
        existing = parent;
    }
    let mut resolved = canonicalize(existing).await?;
    for component in missing.iter().rev() {
        resolved.push(component);
    }
    Ok(resolved)
}
