#![cfg_attr(not(feature = "runtime-dispatch-simd"), no_std)]
extern crate alloc;

mod counter;

pub use counter::count_lines;
