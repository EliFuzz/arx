use crate::counter::simd::vector_chunk_count::{
    FourVectorChunkCount, count_four_vector_chunks, tail_mask,
};
use core::arch::aarch64::{
    uint8x16_t, uint8x16x4_t, vaddlvq_u8, vandq_u8, vceqq_u8, vdupq_n_u8, vld1q_u8, vld1q_u8_x4,
    vsubq_u8,
};

const MASK: [u8; 32] = tail_mask::<32, 16>();

#[target_feature(enable = "neon")]
unsafe fn u8x16_from_offset(slice: &[u8], offset: usize) -> uint8x16_t {
    unsafe { vld1q_u8(slice.as_ptr().add(offset).cast()) }
}

#[target_feature(enable = "neon")]
unsafe fn u8x16_x4_from_offset(
    slice: &[u8],
    offset: usize,
) -> (uint8x16_t, uint8x16_t, uint8x16_t, uint8x16_t) {
    unsafe {
        let uint8x16x4_t(h1, h2, h3, h4) = vld1q_u8_x4(slice.as_ptr().add(offset).cast());
        (h1, h2, h3, h4)
    }
}

#[target_feature(enable = "neon")]
unsafe fn sum(u8s: uint8x16_t) -> usize {
    vaddlvq_u8(u8s) as usize
}

unsafe fn sum4(u1: uint8x16_t, u2: uint8x16_t, u3: uint8x16_t, u4: uint8x16_t) -> usize {
    unsafe { ((vaddlvq_u8(u1) + vaddlvq_u8(u2)) + (vaddlvq_u8(u3) + vaddlvq_u8(u4))) as usize }
}

#[target_feature(enable = "neon")]
pub(in crate::counter) unsafe fn chunk_count(haystack: &[u8], needle: u8) -> usize {
    unsafe {
        count_four_vector_chunks(
            haystack,
            needle,
            FourVectorChunkCount {
                mask: &MASK,
                splat: |needle| vdupq_n_u8(needle),
                zero: || vdupq_n_u8(0),
                load: |slice: &[u8], offset| u8x16_from_offset(slice, offset),
                load_four: |slice: &[u8], offset| u8x16_x4_from_offset(slice, offset),
                equal: |left, right| vceqq_u8(left, right),
                subtract: |left, right| vsubq_u8(left, right),
                bitand: |left, right| vandq_u8(left, right),
                sum: |values| sum(values),
                sum_four: |one, two, three, four| sum4(one, two, three, four),
            },
        )
    }
}
