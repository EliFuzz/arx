use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use unicase::UniCase;

fn parse_tsv(input: &str) -> impl Iterator<Item = Vec<&str>> {
    input
        .lines()
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter(|line| !line.is_empty())
        .map(|line| line.split('\t').collect())
}

fn write_dfa_dict<W: Write>(
    writer: &mut W,
    name: &str,
    value_type: &str,
    entries: Vec<(String, String)>,
) {
    writeln!(writer, "use std::sync::LazyLock;").expect("write");
    writeln!(writer, "use crate::types::{{DfaDict, InsensitiveStr, OrderedMap}};").expect("write");
    writeln!(writer).expect("write");

    let mut entries = entries;
    entries.sort_by(|a, b| UniCase::unicode(a.0.as_str()).cmp(&UniCase::unicode(b.0.as_str())));

    let mut smallest = usize::MAX;
    let mut largest = usize::MIN;
    for (key, _) in &entries {
        smallest = smallest.min(key.len());
        largest = largest.max(key.len());
    }
    if largest == 0 {
        smallest = 0;
    }

    writeln!(writer, "static {name}_NEEDLES: &[&[u8]] = &[").expect("write");
    for (key, _) in entries.iter().filter(|(k, _)| k.is_ascii()) {
        writeln!(writer, "    b{key:?},").expect("write");
    }
    writeln!(writer, "];").expect("write");
    writeln!(writer).expect("write");

    writeln!(writer, "static {name}_PATTERN_VALUES: &[{value_type}] = &[").expect("write");
    for (_, value) in entries.iter().filter(|(k, _)| k.is_ascii()) {
        writeln!(writer, "    {value},").expect("write");
    }
    writeln!(writer, "];").expect("write");
    writeln!(writer).expect("write");

    let mut u_smallest = usize::MAX;
    let mut u_largest = usize::MIN;
    writeln!(
        writer,
        "static {name}_UNICODE_TABLE: OrderedMap<InsensitiveStr<'static>, {value_type}> = OrderedMap {{"
    )
    .expect("write");
    writeln!(writer, "    keys: &[").expect("write");
    for (key, _) in entries.iter().filter(|(k, _)| !k.is_ascii()) {
        u_smallest = u_smallest.min(key.len());
        u_largest = u_largest.max(key.len());
        writeln!(writer, "        InsensitiveStr({key:?}),").expect("write");
    }
    if u_largest == 0 {
        u_smallest = 0;
    }
    writeln!(writer, "    ],").expect("write");
    writeln!(writer, "    values: &[").expect("write");
    for (_, value) in entries.iter().filter(|(k, _)| !k.is_ascii()) {
        writeln!(writer, "        {value},").expect("write");
    }
    writeln!(writer, "    ],").expect("write");
    writeln!(writer, "    range: {u_smallest}..={u_largest},").expect("write");
    writeln!(writer, "}};").expect("write");
    writeln!(writer).expect("write");

    writeln!(writer, "pub static {name}: LazyLock<DfaDict<{value_type}>> = LazyLock::new(|| {{")
        .expect("write");
    writeln!(writer, "    DfaDict::new(").expect("write");
    writeln!(writer, "        {name}_NEEDLES,").expect("write");
    writeln!(writer, "        {name}_PATTERN_VALUES,").expect("write");
    writeln!(writer, "        &{name}_UNICODE_TABLE,").expect("write");
    writeln!(writer, "        {smallest}..={largest},").expect("write");
    writeln!(writer, "    )").expect("write");
    writeln!(writer, "}});").expect("write");
}

pub fn generate_word_map(out_dir: &Path) {
    let dict = include_str!("assets/words.tsv");
    let entries: Vec<_> = parse_tsv(dict)
        .filter_map(|fields| {
            let mut iter = fields.into_iter();
            let key = iter.next()?;
            if key.is_empty() {
                return None;
            }
            let corrections: Vec<_> = iter.map(|f| format!("\"{f}\"")).collect();
            let value = format!("&[{}]", corrections.join(", "));
            Some((key.to_owned(), value))
        })
        .collect();

    let path = out_dir.join("word.rs");
    let file = File::create(&path).expect("create word.rs");
    let mut writer = BufWriter::new(file);
    write_dfa_dict(&mut writer, "WORD", "&[&str]", entries);
    writer.flush().expect("flush");
}

pub fn generate_english_map(out_dir: &Path) {
    let dict = include_str!("assets/english.tsv");
    let entries: Vec<_> = parse_tsv(dict)
        .filter_map(|fields| {
            let key = fields.into_iter().next()?;
            if key.is_empty() {
                return None;
            }
            Some((key.to_owned(), "()".to_owned()))
        })
        .collect();

    let path = out_dir.join("english.rs");
    let file = File::create(&path).expect("create english.rs");
    let mut writer = BufWriter::new(file);
    write_dfa_dict(&mut writer, "ENGLISH", "()", entries);
    writer.flush().expect("flush");
}

pub fn generate_allowed_map(out_dir: &Path) {
    let dict = include_str!("assets/allowed.tsv");
    let entries: Vec<_> = parse_tsv(dict)
        .filter_map(|fields| {
            let key = fields.into_iter().next()?;
            if key.is_empty() {
                return None;
            }
            Some((key.to_owned(), "()".to_owned()))
        })
        .collect();

    let path = out_dir.join("allowed.rs");
    let file = File::create(&path).expect("create allowed.rs");
    let mut writer = BufWriter::new(file);
    write_dfa_dict(&mut writer, "ALLOWED", "()", entries);
    writer.flush().expect("flush");
}
