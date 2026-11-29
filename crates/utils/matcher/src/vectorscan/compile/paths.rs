use std::path::{Path, PathBuf};

const VECTORSCAN_INSTALL: &str = "build/vectorscan";

pub fn vectorscan_dirs() -> (PathBuf, PathBuf) {
    let install_dir = crate_dir().join(VECTORSCAN_INSTALL);
    let include_dir = install_dir.join("include");
    let lib_dir = resolve_lib_dir(&install_dir);
    (include_dir, lib_dir)
}

pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn resolve_lib_dir(install_dir: &Path) -> PathBuf {
    let lib64 = install_dir.join("lib64");
    match lib64.join("libhs.a").exists() {
        true => lib64,
        false => install_dir.join("lib"),
    }
}
