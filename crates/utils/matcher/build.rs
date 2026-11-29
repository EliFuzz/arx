use std::path::{Path, PathBuf};

const VECTORSCAN_INSTALL: &str = "build/vectorscan";

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("`{name}` should be set in the environment"))
}

fn install_dir(manifest_dir: &Path) -> PathBuf {
    manifest_dir.join(VECTORSCAN_INSTALL)
}

fn lib_dir(install_dir: &Path) -> PathBuf {
    let lib64 = install_dir.join("lib64");
    if lib64.join("libhs.a").exists() {
        return lib64;
    }
    install_dir.join("lib")
}

fn emit_cxx_runtime_link() {
    let target = env("TARGET");
    if target.contains("apple") {
        println!("cargo:rustc-link-lib=c++");
    } else if !target.contains("msvc") {
        println!("cargo:rustc-link-lib=stdc++");
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=src/vectorscan/bindings.rs");

    let runtime_enabled = std::env::var_os("CARGO_FEATURE_VSCAN").is_some();
    let gen_enabled = std::env::var_os("CARGO_FEATURE_GEN").is_some();

    if !runtime_enabled && !gen_enabled {
        return;
    }

    let manifest_dir = PathBuf::from(env("CARGO_MANIFEST_DIR"));
    let install_dir = install_dir(&manifest_dir);
    let lib_search_dir = lib_dir(&install_dir);
    let include_dir = install_dir.join("include");

    if runtime_enabled {
        if !lib_search_dir.join("libhs.a").exists() {
            panic!(
                "libhs.a not found in `{}`. Build Vectorscan first with `make vectorscan` in `{}`.",
                lib_search_dir.display(),
                manifest_dir.display()
            );
        }
        println!("cargo:rustc-link-search=native={}", lib_search_dir.display());
        println!("cargo:rustc-link-lib=static=hs");
        emit_cxx_runtime_link();
    }

    #[cfg(feature = "gen")]
    {
        let out_dir = PathBuf::from(env("OUT_DIR"));
        let bindings = bindgen::Builder::default()
            .header(manifest_dir.join("wrapper.h").to_string_lossy())
            .clang_arg(format!("-I{}", include_dir.display()))
            .rust_edition(bindgen::RustEdition::Edition2024)
            .allowlist_function("hs_.*")
            .allowlist_type("hs_.*")
            .allowlist_var("HS_.*")
            .generate_comments(false)
            .generate()
            .expect("failed to generate Vectorscan bindings");
        bindings
            .write_to_file(out_dir.join("bindings.rs"))
            .expect("failed to write Vectorscan bindings");
    }

    let _ = include_dir;
}
