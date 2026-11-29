use std::fs;
use std::path::{Component, Path, PathBuf};

enum WalkAction {
    Continue,
    Break,
    Return(PathBuf),
}

fn walk_components(path: &Path, mut visit: impl FnMut(&Path) -> WalkAction) -> Option<PathBuf> {
    let mut current = PathBuf::new();
    for component in path.components() {
        match component {
            Component::RootDir => {
                current.push(Path::new("/"));
                continue;
            }
            Component::CurDir => continue,
            Component::ParentDir => {
                current.pop();
                continue;
            }
            Component::Normal(part) => current.push(part),
            Component::Prefix(_) => continue,
        }
        match visit(&current) {
            WalkAction::Continue => {}
            WalkAction::Break => break,
            WalkAction::Return(p) => return Some(p),
        }
    }
    None
}

pub(in crate::os::linux::fs) fn canonical_target_if_symlinked(path: &Path) -> Option<PathBuf> {
    walk_components(path, |current| {
        let metadata = match fs::symlink_metadata(current) {
            Ok(m) => m,
            Err(_) => return WalkAction::Break,
        };
        if metadata.file_type().is_symlink() {
            if let Some(target) = fs::canonicalize(path).ok().filter(|t| t.as_path() != path) {
                return WalkAction::Return(target);
            }
            return WalkAction::Break;
        }
        WalkAction::Continue
    })
}

pub(in crate::os::linux::fs) fn is_within(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path.starts_with(root))
}

pub(in crate::os::linux::fs) fn first_writable_symlink_component(
    target_path: &Path,
    allowed_write_paths: &[PathBuf],
) -> Option<PathBuf> {
    walk_components(target_path, |current| {
        let metadata = match fs::symlink_metadata(current) {
            Ok(m) => m,
            Err(_) => return WalkAction::Break,
        };
        if metadata.file_type().is_symlink() && is_within(current, allowed_write_paths) {
            return WalkAction::Return(current.to_path_buf());
        }
        WalkAction::Continue
    })
}

pub(in crate::os::linux::fs) fn find_first_non_existent_component(
    target_path: &Path,
) -> Option<PathBuf> {
    walk_components(target_path, |current| {
        if !current.exists() {
            WalkAction::Return(current.to_path_buf())
        } else {
            WalkAction::Continue
        }
    })
}
