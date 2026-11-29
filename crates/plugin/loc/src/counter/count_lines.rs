use crate::counter::count::count;

pub fn count_lines(buffer: &[u8]) -> usize {
    count(buffer, b'\n')
}
