use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(feature = "plugin-asr_whistle")]
    {
        use std::env::var;

        let manifest_dir = var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rerun-if-changed=vendor/cactus/libneedle.a");
        println!("cargo:rustc-link-search=native={manifest_dir}/vendor/cactus");
        println!("cargo:rustc-link-lib=static=needle");
        println!("cargo:rustc-link-lib=c++");
    }
    Ok(())
}
