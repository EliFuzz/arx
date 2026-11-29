mod count;
mod count_lines;

#[cfg(any(
    all(feature = "runtime-dispatch-simd", any(target_arch = "x86", target_arch = "x86_64")),
    all(target_arch = "aarch64", target_endian = "little"),
    target_arch = "wasm32"
))]
mod simd;

pub use crate::counter::count_lines::count_lines;
