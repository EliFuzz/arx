pub fn escape_line_breaks(value: impl Into<String>) -> String {
    value.into().replace('\r', "\\r").replace('\n', "\\n")
}

pub fn inline_string(value: &str) -> String {
    let mut extra = 0;
    for byte in value.bytes() {
        extra += match byte {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' => 1,
            _ => 0,
        };
    }

    let mut output = String::with_capacity(value.len() + extra + 2);
    output.push('"');

    let mut start = 0;
    for (index, byte) in value.bytes().enumerate() {
        let replacement = match byte {
            b'"' => "\\\"",
            b'\\' => "\\\\",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            _ => continue,
        };
        output.push_str(&value[start..index]);
        output.push_str(replacement);
        start = index + 1;
    }

    output.push_str(&value[start..]);
    output.push('"');
    output
}
