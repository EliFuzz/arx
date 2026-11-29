use core::{mem, ptr};

pub(in crate::counter) fn count(haystack: &[u8], needle: u8) -> usize {
    if haystack.len() >= 32 {
        #[cfg(all(feature = "runtime-dispatch-simd", target_arch = "x86_64"))]
        {
            if is_x86_feature_detected!("avx2") {
                unsafe {
                    return crate::counter::simd::x86_avx2::chunk_count(haystack, needle);
                }
            }
        }
    }

    if haystack.len() >= 16 {
        #[cfg(all(
            feature = "runtime-dispatch-simd",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        {
            if is_x86_feature_detected!("sse2") {
                unsafe {
                    return crate::counter::simd::x86_sse2::chunk_count(haystack, needle);
                }
            }
        }
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        {
            unsafe {
                return crate::counter::simd::aarch64::chunk_count(haystack, needle);
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            unsafe {
                return crate::counter::simd::wasm::chunk_count(haystack, needle);
            }
        }
    }

    if haystack.len() >= mem::size_of::<usize>() {
        return chunk_count(haystack, needle);
    }

    haystack.iter().fold(0, |n, c| n + (*c == needle) as usize)
}

fn splat(byte: u8) -> usize {
    let lo = usize::MAX / 0xFF;
    lo * byte as usize
}

unsafe fn usize_load_unchecked(bytes: &[u8], offset: usize) -> usize {
    unsafe {
        let mut output = 0;
        ptr::copy_nonoverlapping(
            bytes.as_ptr().add(offset),
            (&mut output as *mut usize).cast::<u8>(),
            mem::size_of::<usize>(),
        );
        output
    }
}

fn bytewise_equal(lhs: usize, rhs: usize) -> usize {
    let lo = usize::MAX / 0xFF;
    let hi = lo << 7;

    let x = lhs ^ rhs;
    !((((x & !hi) + !hi) | x) >> 7) & lo
}

fn sum_usize(values: usize) -> usize {
    let every_other_byte_lo = usize::MAX / 0xFFFF;
    let every_other_byte = every_other_byte_lo * 0xFF;

    let pair_sum: usize = (values & every_other_byte) + ((values >> 8) & every_other_byte);

    pair_sum.wrapping_mul(every_other_byte_lo) >> ((mem::size_of::<usize>() - 2) * 8)
}

fn chunk_count(haystack: &[u8], needle: u8) -> usize {
    let chunksize = mem::size_of::<usize>();
    assert!(haystack.len() >= chunksize);

    unsafe {
        let mut offset = 0;
        let mut count = 0;

        let needles = splat(needle);

        while haystack.len() >= offset + chunksize * 255 {
            let mut counts = 0;
            for _ in 0..255 {
                counts += bytewise_equal(usize_load_unchecked(haystack, offset), needles);
                offset += chunksize;
            }
            count += sum_usize(counts);
        }

        let mut counts = 0;
        for i in 0..(haystack.len() - offset) / chunksize {
            counts +=
                bytewise_equal(usize_load_unchecked(haystack, offset + i * chunksize), needles);
        }
        if !haystack.len().is_multiple_of(8) {
            let mask = usize::from_le(!(!0 >> ((haystack.len() % chunksize) * 8)));
            counts +=
                bytewise_equal(usize_load_unchecked(haystack, haystack.len() - chunksize), needles)
                    & mask;
        }
        count += sum_usize(counts);

        count
    }
}
