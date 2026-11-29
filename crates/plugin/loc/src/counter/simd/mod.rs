mod vector_chunk_count;

#[cfg(all(feature = "runtime-dispatch-simd", any(target_arch = "x86", target_arch = "x86_64")))]
pub(in crate::counter) mod x86_sse2;

#[cfg(all(feature = "runtime-dispatch-simd", target_arch = "x86_64"))]
pub(in crate::counter) mod x86_avx2;

#[cfg(target_arch = "aarch64")]
pub(in crate::counter) mod aarch64;

#[cfg(target_arch = "wasm32")]
pub(in crate::counter) mod wasm;
