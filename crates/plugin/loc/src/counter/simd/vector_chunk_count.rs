pub(in crate::counter::simd) const fn tail_mask<const LEN: usize, const START: usize>() -> [u8; LEN]
{
    let mut mask = [0; LEN];
    let mut index = START;

    while index < LEN {
        mask[index] = 255;
        index += 1;
    }

    mask
}

#[cfg(all(feature = "runtime-dispatch-simd", any(target_arch = "x86", target_arch = "x86_64")))]
pub(in crate::counter::simd) struct SingleVectorChunkCount<
    'mask,
    Splat,
    Zero,
    Load,
    Equal,
    Subtract,
    BitAnd,
    Sum,
> {
    pub(in crate::counter::simd) width: usize,
    pub(in crate::counter::simd) mask: &'mask [u8],
    pub(in crate::counter::simd) splat: Splat,
    pub(in crate::counter::simd) zero: Zero,
    pub(in crate::counter::simd) load: Load,
    pub(in crate::counter::simd) equal: Equal,
    pub(in crate::counter::simd) subtract: Subtract,
    pub(in crate::counter::simd) bitand: BitAnd,
    pub(in crate::counter::simd) sum: Sum,
}

#[inline(always)]
#[cfg(all(feature = "runtime-dispatch-simd", any(target_arch = "x86", target_arch = "x86_64")))]
pub(in crate::counter::simd) fn count_single_vector_chunks<
    Vector,
    Splat,
    Zero,
    Load,
    Equal,
    Subtract,
    BitAnd,
    Sum,
>(
    haystack: &[u8],
    needle: u8,
    mut ops: SingleVectorChunkCount<'_, Splat, Zero, Load, Equal, Subtract, BitAnd, Sum>,
) -> usize
where
    Vector: Copy,
    Splat: FnMut(u8) -> Vector,
    Zero: FnMut() -> Vector,
    Load: FnMut(&[u8], usize) -> Vector,
    Equal: FnMut(Vector, Vector) -> Vector,
    Subtract: FnMut(Vector, Vector) -> Vector,
    BitAnd: FnMut(Vector, Vector) -> Vector,
    Sum: FnMut(Vector) -> usize,
{
    let width = ops.width;
    assert!(haystack.len() >= width);

    let mut offset = 0;
    let mut count = 0;
    let needles = (ops.splat)(needle);

    while haystack.len() >= offset + width * 255 {
        let mut counts = (ops.zero)();
        for _ in 0..255 {
            counts = (ops.subtract)(counts, (ops.equal)((ops.load)(haystack, offset), needles));
            offset += width;
        }
        count += (ops.sum)(counts);
    }

    if haystack.len() >= offset + width * 128 {
        let mut counts = (ops.zero)();
        for _ in 0..128 {
            counts = (ops.subtract)(counts, (ops.equal)((ops.load)(haystack, offset), needles));
            offset += width;
        }
        count += (ops.sum)(counts);
    }

    let mut counts = (ops.zero)();
    for i in 0..(haystack.len() - offset) / width {
        counts =
            (ops.subtract)(counts, (ops.equal)((ops.load)(haystack, offset + i * width), needles));
    }
    if !haystack.len().is_multiple_of(width) {
        counts = (ops.subtract)(
            counts,
            (ops.bitand)(
                (ops.equal)((ops.load)(haystack, haystack.len() - width), needles),
                (ops.load)(ops.mask, haystack.len() % width),
            ),
        );
    }

    count + (ops.sum)(counts)
}

#[cfg(any(all(target_arch = "aarch64", target_endian = "little"), target_arch = "wasm32"))]
pub(in crate::counter::simd) struct FourVectorChunkCount<
    'mask,
    Splat,
    Zero,
    Load,
    LoadFour,
    Equal,
    Subtract,
    BitAnd,
    Sum,
    SumFour,
> {
    pub(in crate::counter::simd) mask: &'mask [u8],
    pub(in crate::counter::simd) splat: Splat,
    pub(in crate::counter::simd) zero: Zero,
    pub(in crate::counter::simd) load: Load,
    pub(in crate::counter::simd) load_four: LoadFour,
    pub(in crate::counter::simd) equal: Equal,
    pub(in crate::counter::simd) subtract: Subtract,
    pub(in crate::counter::simd) bitand: BitAnd,
    pub(in crate::counter::simd) sum: Sum,
    pub(in crate::counter::simd) sum_four: SumFour,
}

#[inline(always)]
#[cfg(any(all(target_arch = "aarch64", target_endian = "little"), target_arch = "wasm32"))]
pub(in crate::counter::simd) fn count_four_vector_chunks<
    Vector,
    Splat,
    Zero,
    Load,
    LoadFour,
    Equal,
    Subtract,
    BitAnd,
    Sum,
    SumFour,
>(
    haystack: &[u8],
    needle: u8,
    mut ops: FourVectorChunkCount<
        '_,
        Splat,
        Zero,
        Load,
        LoadFour,
        Equal,
        Subtract,
        BitAnd,
        Sum,
        SumFour,
    >,
) -> usize
where
    Vector: Copy,
    Splat: FnMut(u8) -> Vector,
    Zero: FnMut() -> Vector,
    Load: FnMut(&[u8], usize) -> Vector,
    LoadFour: FnMut(&[u8], usize) -> (Vector, Vector, Vector, Vector),
    Equal: FnMut(Vector, Vector) -> Vector,
    Subtract: FnMut(Vector, Vector) -> Vector,
    BitAnd: FnMut(Vector, Vector) -> Vector,
    Sum: FnMut(Vector) -> usize,
    SumFour: FnMut(Vector, Vector, Vector, Vector) -> usize,
{
    assert!(haystack.len() >= 16);

    let mut offset = 0;
    let mut count = 0;
    let needles = (ops.splat)(needle);

    while haystack.len() >= offset + 64 * 255 {
        let (mut count1, mut count2, mut count3, mut count4) =
            ((ops.zero)(), (ops.zero)(), (ops.zero)(), (ops.zero)());
        for _ in 0..255 {
            let (h1, h2, h3, h4) = (ops.load_four)(haystack, offset);
            count1 = (ops.subtract)(count1, (ops.equal)(h1, needles));
            count2 = (ops.subtract)(count2, (ops.equal)(h2, needles));
            count3 = (ops.subtract)(count3, (ops.equal)(h3, needles));
            count4 = (ops.subtract)(count4, (ops.equal)(h4, needles));
            offset += 64;
        }
        count += (ops.sum_four)(count1, count2, count3, count4);
    }

    let (mut count1, mut count2, mut count3, mut count4) =
        ((ops.zero)(), (ops.zero)(), (ops.zero)(), (ops.zero)());
    for _ in 0..(haystack.len() - offset) / 64 {
        let (h1, h2, h3, h4) = (ops.load_four)(haystack, offset);
        count1 = (ops.subtract)(count1, (ops.equal)(h1, needles));
        count2 = (ops.subtract)(count2, (ops.equal)(h2, needles));
        count3 = (ops.subtract)(count3, (ops.equal)(h3, needles));
        count4 = (ops.subtract)(count4, (ops.equal)(h4, needles));
        offset += 64;
    }
    count += (ops.sum_four)(count1, count2, count3, count4);

    let mut counts = (ops.zero)();
    for i in 0..(haystack.len() - offset) / 16 {
        counts =
            (ops.subtract)(counts, (ops.equal)((ops.load)(haystack, offset + i * 16), needles));
    }
    if !haystack.len().is_multiple_of(16) {
        counts = (ops.subtract)(
            counts,
            (ops.bitand)(
                (ops.equal)((ops.load)(haystack, haystack.len() - 16), needles),
                (ops.load)(ops.mask, haystack.len() % 16),
            ),
        );
    }

    count + (ops.sum)(counts)
}
