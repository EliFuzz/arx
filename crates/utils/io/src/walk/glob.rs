use crate::walk::WalkOutcome;
use anyhow::Result;
use ignore::overrides::OverrideBuilder;
use ignore::{WalkBuilder, WalkState::Continue};
use std::path::Path;
use std::thread::available_parallelism;

pub fn walk_glob<I, P, S, F>(root: P, globs: I, cb: F) -> Result<()>
where
    I: IntoIterator<Item = S>,
    P: AsRef<Path>,
    S: AsRef<str>,
    F: Fn(&Path) -> WalkOutcome + Sync,
{
    let root = root.as_ref();

    let mut overrides = OverrideBuilder::new(root);
    for glob in globs {
        overrides.add(glob.as_ref())?;
    }
    let overrides = overrides.build()?;
    if overrides.is_empty() {
        return Ok(());
    }

    let mut walker = WalkBuilder::new(root);
    walker
        .standard_filters(false)
        .same_file_system(true)
        .threads(available_parallelism().map(|value| value.get()).unwrap_or(1))
        .overrides(overrides)
        .build_parallel()
        .run(|| {
            let cb = &cb;
            Box::new(move |result| match result {
                Ok(entry) if entry.file_type().is_some_and(|file_type| file_type.is_file()) => {
                    cb(entry.path()).into()
                }
                _ => Continue,
            })
        });
    Ok(())
}
