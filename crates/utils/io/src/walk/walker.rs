use crate::walk::default_ignore_dirs::DEFAULT_IGNORE_DIRS;
use crate::walk::default_ignore_exact_paths::DEFAULT_IGNORE_EXACT_PATHS;
use crate::walk::default_ignore_files::DEFAULT_IGNORE_ITEMS;
use crate::walk::default_supported_files::SUPPORTED_FILE_EXTENSIONS;
use anyhow::Result;
use ignore::overrides::{Override, OverrideBuilder};
use ignore::types::{Types, TypesBuilder};
use ignore::{WalkBuilder, WalkState};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::thread::available_parallelism;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WalkOutcome {
    Continue,
    Skip,
    Quit,
}

impl From<WalkOutcome> for WalkState {
    fn from(value: WalkOutcome) -> Self {
        match value {
            WalkOutcome::Continue => Self::Continue,
            WalkOutcome::Skip => Self::Skip,
            WalkOutcome::Quit => Self::Quit,
        }
    }
}

pub fn walk<I, P, F>(paths: I, cb: F) -> Result<()>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
    F: Fn(&Path) -> WalkOutcome + Send + Sync + 'static,
{
    let mut iter = paths.into_iter();
    let Some(first) = iter.next() else {
        return Ok(());
    };
    let mut b = WalkBuilder::new(first.as_ref());
    for p in iter {
        b.add(p.as_ref());
    }
    b.standard_filters(true)
        .git_ignore(true)
        .git_exclude(true)
        .ignore(true)
        .require_git(false)
        .same_file_system(true)
        .threads(available_parallelism().map(|value| value.get()).unwrap_or(1))
        .overrides(default_overrides().clone())
        .types(default_types().clone());
    let cb = Arc::new(cb);
    b.build_parallel().run(|| {
        let cb = Arc::clone(&cb);
        Box::new(move |r| match r {
            Ok(e) => match e.file_type() {
                Some(ft) if ft.is_file() => cb(e.path()).into(),
                _ => WalkState::Continue,
            },
            Err(_) => WalkState::Continue,
        })
    });
    Ok(())
}

fn default_overrides() -> &'static Override {
    static OV: OnceLock<Override> = OnceLock::new();
    OV.get_or_init(|| {
        let mut b = OverrideBuilder::new("/");
        for item in DEFAULT_IGNORE_ITEMS {
            b.add(item).expect("default ignore item parses");
        }
        for item in DEFAULT_IGNORE_DIRS.iter() {
            b.add(item).expect("default ignore dir parses");
        }
        for item in DEFAULT_IGNORE_EXACT_PATHS.iter() {
            b.add(item).expect("default exact path parses");
        }
        b.build().expect("default overrides builds")
    })
}

fn default_types() -> &'static Types {
    static T: OnceLock<Types> = OnceLock::new();
    T.get_or_init(|| {
        let mut b = TypesBuilder::new();
        for ext in SUPPORTED_FILE_EXTENSIONS.iter().copied() {
            b.add("ext", ext).expect("default type adds");
        }
        b.select("ext");
        b.build().expect("default types builds")
    })
}
