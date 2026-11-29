use std::fmt::Write;

pub(in crate::os::macos) fn escape(s: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (i, &b) in s.as_bytes().iter().enumerate() {
        let esc = match b {
            b'\\' => "\\\\",
            b'"' => "\\\"",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            b'\0' => "\\0",
            0x01..=0x1f | 0x7f => {
                out.push_str(&s[last..i]);
                write!(out, "\\x{b:02x}").ok();
                last = i + 1;
                continue;
            }
            _ => continue,
        };
        out.push_str(&s[last..i]);
        out.push_str(esc);
        last = i + 1;
    }
    out.push_str(&s[last..]);
    out
}
