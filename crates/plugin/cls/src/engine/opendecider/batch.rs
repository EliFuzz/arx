use std::iter::repeat_n;

pub fn padded(batch: &[Vec<u32>], pad_id: u32) -> (usize, Vec<u32>) {
    let width = batch.iter().map(Vec::len).max().unwrap_or(0);
    let ids = batch
        .iter()
        .flat_map(|row| row.iter().copied().chain(repeat_n(pad_id, width - row.len())))
        .collect();
    (width, ids)
}
