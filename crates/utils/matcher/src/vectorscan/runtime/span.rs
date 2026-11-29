#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub id: u32,
    pub start: usize,
    pub end: usize,
}

pub fn replace_spans<F>(input: &[u8], mut spans: Vec<Span>, mut write: F) -> Vec<u8>
where
    F: FnMut(&Span, &mut Vec<u8>),
{
    spans.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
    let mut output = Vec::with_capacity(input.len());
    let mut cursor: usize = 0;
    for span in &spans {
        match span.start >= cursor && span.end <= input.len() {
            false => continue,
            true => {
                output.extend_from_slice(&input[cursor..span.start]);
                write(span, &mut output);
                cursor = span.end;
            }
        }
    }
    output.extend_from_slice(&input[cursor..]);
    output
}
