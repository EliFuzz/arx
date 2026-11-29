use crate::counter::simd::vector_chunk_count::{
    SingleVectorChunkCount, count_single_vector_chunks, tail_mask,
};
#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_cvtsi128_si32, _mm_loadu_si128, _mm_sad_epu8,
    _mm_set1_epi8, _mm_setzero_si128, _mm_shuffle_epi32, _mm_sub_epi8,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, _mm_and_si128, _mm_cmpeq_epi8, _mm_cvtsi128_si32, _mm_loadu_si128, _mm_sad_epu8,
    _mm_set1_epi8, _mm_setzero_si128, _mm_shuffle_epi32, _mm_sub_epi8,
};

const MASK: [u8; 32] = tail_mask::<32, 16>();

#[target_feature(enable = "sse2")]
unsafe fn _mm_set1_epu8(a: u8) -> __m128i {
    _mm_set1_epi8(a as i8)
}

#[target_feature(enable = "sse2")]
unsafe fn mm_from_offset(slice: &[u8], offset: usize) -> __m128i {
    _mm_loadu_si128(slice.as_ptr().offset(offset as isize) as *const _)
}

#[target_feature(enable = "sse2")]
unsafe fn sum(u8s: __m128i) -> usize {
    let sums = _mm_sad_epu8(u8s, _mm_setzero_si128());
    (_mm_cvtsi128_si32(sums) + _mm_cvtsi128_si32(_mm_shuffle_epi32(sums, 0xaa))) as usize
}

#[target_feature(enable = "sse2")]
pub(in crate::counter) unsafe fn chunk_count(haystack: &[u8], needle: u8) -> usize {
    count_single_vector_chunks(
        haystack,
        needle,
        SingleVectorChunkCount {
            width: 16,
            mask: &MASK,
            splat: |needle| unsafe { _mm_set1_epu8(needle) },
            zero: || unsafe { _mm_setzero_si128() },
            load: |slice: &[u8], offset| unsafe { mm_from_offset(slice, offset) },
            equal: |left, right| unsafe { _mm_cmpeq_epi8(left, right) },
            subtract: |left, right| unsafe { _mm_sub_epi8(left, right) },
            bitand: |left, right| unsafe { _mm_and_si128(left, right) },
            sum: |values| unsafe { sum(values) },
        },
    )
}
