use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(feature = "plugin-asr_whistle")]
    {
        use std::env::var;
        use std::path::Path;
        use std::process::Command;

        let os = var("CARGO_CFG_TARGET_OS")?;
        let library_dir = format!("{}/vendor/cactus", var("CARGO_MANIFEST_DIR")?);
        let library = format!("{library_dir}/libneedle.a");
        if !Path::new(&library).exists() {
            let arch = var("CARGO_CFG_TARGET_ARCH")?.replace("aarch64", "arm64");
            let url = format!(
                "https://huggingface.co/Cactus-Compute/cactus/resolve/main/releases/4.2.2/{os}-{arch}/libcactus.a"
            );
            let status = Command::new("curl")
                .args(["-fL", "--create-dirs", "-o", &library, &url])
                .status()?;
        }
        println!("cargo:rerun-if-changed=vendor/cactus/libneedle.a");
        println!("cargo:rustc-link-search=native={library_dir}");
        println!("cargo:rustc-link-lib=static=needle");
        println!("cargo:rustc-link-lib={}", if os == "macos" { "c++" } else { "stdc++" });
    }
    Ok(())
}
