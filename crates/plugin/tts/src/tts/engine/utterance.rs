pub fn split_sentences(text: &str) -> Vec<String> {
    let mut previous = ' ';
    text.split_inclusive(|c: char| {
        let end =
            c == '\n' || matches!(c, '।' | '॥') || (c.is_whitespace() && ".!?…".contains(previous));
        previous = c;
        end
    })
    .map(str::trim)
    .filter(|sentence| !sentence.is_empty())
    .map(str::to_owned)
    .collect()
}

pub fn pcm16(samples: &[f32]) -> Vec<u8> {
    samples
        .iter()
        .flat_map(|sample| ((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
        .collect()
}
