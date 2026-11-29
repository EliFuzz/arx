use crate::counter::simd::vector_chunk_count::{
    SingleVectorChunkCount, count_single_vector_chunks, tail_mask,
};
use core::arch::x86_64::{
    __m256i, _mm256_and_si256, _mm256_cmpeq_epi8, _mm256_extract_epi64, _mm256_loadu_si256,
    _mm256_sad_epu8, _mm256_set1_epi8, _mm256_setzero_si256, _mm256_sub_epi8,
};

#[target_feature(enable = "avx2")]
unsafe fn _mm256_set1_epu8(a: u8) -> __m256i {
    _mm256_set1_epi8(a as i8)
}

const MASK: [u8; 64] = tail_mask::<64, 32>();

#[target_feature(enable = "avx2")]
unsafe fn mm256_from_offset(slice: &[u8], offset: usize) -> __m256i {
    _mm256_loadu_si256(slice.as_ptr().add(offset) as *const _)
}

#[target_feature(enable = "avx2")]
unsafe fn sum(u8s: __m256i) -> usize {
    let sums = _mm256_sad_epu8(u8s, _mm256_setzero_si256());
    (_mm256_extract_epi64(sums, 0)
        + _mm256_extract_epi64(sums, 1)
        + _mm256_extract_epi64(sums, 2)
        + _mm256_extract_epi64(sums, 3)) as usize
}

#[target_feature(enable = "avx2")]
pub(in crate::counter) unsafe fn chunk_count(haystack: &[u8], needle: u8) -> usize {
    count_single_vector_chunks(
        haystack,
        needle,
        SingleVectorChunkCount {
            width: 32,
            mask: &MASK,
            splat: |needle| unsafe { _mm256_set1_epu8(needle) },
            zero: || unsafe { _mm256_setzero_si256() },
            load: |slice: &[u8], offset| unsafe { mm256_from_offset(slice, offset) },
            equal: |left, right| unsafe { _mm256_cmpeq_epi8(left, right) },
            subtract: |left, right| unsafe { _mm256_sub_epi8(left, right) },
            bitand: |left, right| unsafe { _mm256_and_si256(left, right) },
            sum: |values| unsafe { sum(values) },
        },
    )
}
