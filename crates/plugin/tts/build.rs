use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(feature = "plugin-tts_neutts")]
    {
        use cmake::Config;
        use std::env::var;
        use std::fs::read_dir;
        use std::process::Command;

        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-changed=native/runtime");
        let destination = Config::new("src/tts/engine/neutts/native")
            .define("NEUTTS_CHINESE", "OFF")
            .define("NEUTTS_JAPANESE", "OFF")
            .define("CMAKE_STATIC_LIBRARY_PREFIX_C", "lib")
            .define("CMAKE_STATIC_LIBRARY_PREFIX_CXX", "lib")
            .build_target("neutts")
            .build();
        let msvc = var("CARGO_CFG_TARGET_ENV")? == "msvc";
        let extension = if msvc { "lib" } else { "a" };
        let mut directories = vec![destination.join("build")];
        while let Some(directory) = directories.pop() {
            for entry in read_dir(&directory)? {
                let path = entry?.path();
                if path.is_dir() {
                    directories.push(path);
                    continue;
                }
                if path.extension().is_none_or(|found| found != extension) {
                    continue;
                }
                let stem = path.file_stem().and_then(|stem| stem.to_str()).ok_or("archive name")?;
                let name = if msvc { stem } else { stem.strip_prefix("lib").unwrap_or(stem) };
                println!("cargo:rustc-link-search=native={}", directory.display());
                println!("cargo:rustc-link-lib=static:+whole-archive={name}");
            }
        }
        match var("CARGO_CFG_TARGET_OS")?.as_str() {
            "macos" => {
                for framework in [
                    "Accelerate",
                    "CoreML",
                    "CoreVideo",
                    "Foundation",
                    "CoreFoundation",
                    "Security",
                ] {
                    println!("cargo:rustc-link-lib=framework={framework}");
                }
                println!("cargo:rustc-link-lib=c++");
                let runtime =
                    Command::new("cc").arg("--print-file-name=libclang_rt.osx.a").output()?;
                println!("cargo:rustc-link-arg={}", String::from_utf8(runtime.stdout)?.trim());
            }
            _ if !msvc => println!("cargo:rustc-link-lib=stdc++"),
            _ => {}
        }
    }
    Ok(())
}
