use crate::os::unix::fs::cwd_denies;
use anyhow::{Result, bail};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};
use utils_io::{WalkOutcome::Continue, walk_glob};

const MAX_DENY_GLOB_MASKS: usize = 8192;

pub(in crate::os::linux::fs) fn expand_deny_masks(
    writable_roots: &[PathBuf],
    cwd: &Path,
) -> Result<Vec<PathBuf>> {
    let paths = Mutex::new(BTreeSet::new());
    let overflow = AtomicBool::new(false);

    let insert = |path: &Path, limited| {
        if overflow.load(Relaxed) {
            return;
        }

        let canonical = path.canonicalize().ok().filter(|p| p.as_path() != path);
        let mut paths = paths.lock().unwrap();

        if overflow.load(Relaxed) {
            return;
        }

        canonical.into_iter().chain([path.to_path_buf()]).for_each(|p| {
            paths.insert((p.components().count(), p));
        });

        if limited {
            overflow.store(paths.len() > MAX_DENY_GLOB_MASKS, Relaxed);
        }
    };

    cwd_denies(cwd).into_iter().try_for_each(|pattern| -> Result<()> {
        let absolute =
            if pattern.starts_with('/') { pattern } else { format!("{}/{pattern}", cwd.display()) };

        let Some(glob_at) = absolute.find(|c| "*?[]".contains(c)) else {
            let path = Path::new(&absolute);
            if path.exists() {
                insert(path, false);
            }
            return Ok(());
        };

        let Some(base_end) = absolute[..glob_at].rfind('/').filter(|&i| i > 0) else {
            return Ok(());
        };

        let root = Path::new(&absolute[..base_end]);
        if root.is_dir() {
            walk_glob(root, [&absolute[base_end + 1..]], |path| {
                insert(path, true);
                Continue
            })?;
        }

        if overflow.load(Relaxed) {
            bail!("deny glob expansion exceeded {MAX_DENY_GLOB_MASKS} paths");
        }
        Ok(())
    })?;

    Ok(paths
        .into_inner()
        .unwrap()
        .into_iter()
        .filter_map(|(_, path)| {
            (!writable_roots.iter().any(|root| path.starts_with(root))).then_some(path)
        })
        .collect())
}
