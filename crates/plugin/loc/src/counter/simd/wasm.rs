use core::arch::wasm32::{
    u8x16_eq, u8x16_splat, u8x16_sub, u16x8_add, u16x8_extadd_pairwise_u8x16,
    u32x4_extadd_pairwise_u16x8, u32x4_extract_lane, v128, v128_and, v128_load,
};

use crate::counter::simd::vector_chunk_count::{
    FourVectorChunkCount, count_four_vector_chunks, tail_mask,
};

const MASK: [u8; 32] = tail_mask::<32, 16>();

#[target_feature(enable = "simd128")]
unsafe fn u8x16_from_offset(slice: &[u8], offset: usize) -> v128 {
    v128_load(slice.as_ptr().add(offset) as *const _)
}

#[target_feature(enable = "simd128")]
unsafe fn u8x16x4_from_offset(slice: &[u8], offset: usize) -> (v128, v128, v128, v128) {
    (
        v128_load(slice.as_ptr().add(offset + 0) as *const _),
        v128_load(slice.as_ptr().add(offset + 16) as *const _),
        v128_load(slice.as_ptr().add(offset + 32) as *const _),
        v128_load(slice.as_ptr().add(offset + 48) as *const _),
    )
}

#[target_feature(enable = "simd128")]
unsafe fn sum(u8s: v128) -> usize {
    let u16s = u16x8_extadd_pairwise_u8x16(u8s);
    let u32s = u32x4_extadd_pairwise_u16x8(u16s);
    let (u1, u2, u3, u4) = (
        u32x4_extract_lane::<0>(u32s),
        u32x4_extract_lane::<1>(u32s),
        u32x4_extract_lane::<2>(u32s),
        u32x4_extract_lane::<3>(u32s),
    );
    ((u1 + u2) + (u3 + u4)) as usize
}

#[target_feature(enable = "simd128")]
unsafe fn sum4(u1: v128, u2: v128, u3: v128, u4: v128) -> usize {
    let u16s = u16x8_add(
        u16x8_add(u16x8_extadd_pairwise_u8x16(u1), u16x8_extadd_pairwise_u8x16(u2)),
        u16x8_add(u16x8_extadd_pairwise_u8x16(u3), u16x8_extadd_pairwise_u8x16(u4)),
    );
    let u32s = u32x4_extadd_pairwise_u16x8(u16s);
    let (u1, u2, u3, u4) = (
        u32x4_extract_lane::<0>(u32s),
        u32x4_extract_lane::<1>(u32s),
        u32x4_extract_lane::<2>(u32s),
        u32x4_extract_lane::<3>(u32s),
    );
    ((u1 + u2) + (u3 + u4)) as usize
}

#[target_feature(enable = "simd128")]
pub(in crate::counter) unsafe fn chunk_count(haystack: &[u8], needle: u8) -> usize {
    count_four_vector_chunks(
        haystack,
        needle,
        FourVectorChunkCount {
            mask: &MASK,
            splat: |needle| unsafe { u8x16_splat(needle) },
            zero: || unsafe { u8x16_splat(0) },
            load: |slice: &[u8], offset| unsafe { u8x16_from_offset(slice, offset) },
            load_four: |slice: &[u8], offset| unsafe { u8x16x4_from_offset(slice, offset) },
            equal: |left, right| unsafe { u8x16_eq(left, right) },
            subtract: |left, right| unsafe { u8x16_sub(left, right) },
            bitand: |left, right| unsafe { v128_and(left, right) },
            sum: |values| unsafe { sum(values) },
            sum_four: |one, two, three, four| unsafe { sum4(one, two, three, four) },
        },
    )
}
