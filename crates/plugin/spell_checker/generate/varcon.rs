use std::cmp::max;
use std::cmp::min;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::mem::swap;
use std::ops::RangeInclusive;
use std::path::Path;
use std::str::from_utf8;
use unicase::UniCase;

pub fn generate_varcon_trie(out_dir: &Path) {
    let dict = include_str!("assets/varcon.txt");
    let mut word_to_variants: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for line in dict.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split(" / ").map(|w| w.trim()).collect();
        if words.len() < 2 {
            continue;
        }
        for word in &words {
            let key = UniCase::unicode(*word);
            word_to_variants
                .entry(key.to_string())
                .or_insert_with(|| words.iter().map(|w| w.to_string()).collect());
        }
    }

    let data: Vec<_> = word_to_variants
        .iter()
        .map(|(word, variants)| {
            let value = format!(
                "&[{}]",
                variants.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(", ")
            );
            (word.as_str(), value)
        })
        .collect();

    let path = out_dir.join("varcon.rs");
    let file = File::create(&path).expect("create varcon.rs");
    let mut writer = BufWriter::new(file);
    write_trie(&mut writer, "VARCON", "&[&str]", data.into_iter());
    writer.flush().expect("flush");
}

fn write_trie<'d, W: Write>(
    writer: &mut W,
    name: &str,
    value_type: &str,
    data: impl Iterator<Item = (&'d str, String)>,
) {
    writeln!(
        writer,
        "use crate::types::{{InsensitiveStr, OrderedMap, Trie, TrieChild, TrieNode}};"
    )
    .expect("write");
    writeln!(writer).expect("write");

    let mut root = DynRoot::new(data);
    root.burst(64);

    let unicode_table_name = format!("{name}_UNICODE_TABLE");

    writeln!(writer, "pub static {name}: Trie<{value_type}> = Trie {{").expect("write");
    writeln!(writer, "    root: &{},", trie_node_name(name, "")).expect("write");
    writeln!(writer, "    unicode: &{unicode_table_name},").expect("write");
    writeln!(writer, "    range: {}..={},", root.range.start(), root.range.end()).expect("write");
    writeln!(writer, "}};").expect("write");
    writeln!(writer).expect("write");

    write_ordered_map(writer, &unicode_table_name, value_type, &root.unicode);
    writeln!(writer).expect("write");

    let mut nodes = vec![("".to_owned(), &root.root)];
    while let Some((start, node)) = nodes.pop() {
        let node_name = trie_node_name(name, &start);
        let children_name = trie_children_name(name, &start);
        writeln!(writer, "static {node_name}: TrieNode<{value_type}> = TrieNode {{")
            .expect("write");
        let child_type = match &node.children {
            DynChild::Nested(_) => "TrieChild::Nested",
            DynChild::Flat(_) => "TrieChild::Flat",
        };
        writeln!(writer, "    children: {child_type}(&{children_name}),").expect("write");
        if let Some(value) = node.value.as_ref() {
            writeln!(writer, "    value: Some({value}),").expect("write");
        } else {
            writeln!(writer, "    value: None,").expect("write");
        }
        writeln!(writer, "}};").expect("write");
        writeln!(writer).expect("write");

        match &node.children {
            DynChild::Nested(n) => {
                writeln!(
                    writer,
                    "static {children_name}: [Option<&TrieNode<{value_type}>>; 26] = [",
                )
                .expect("write");
                for b in b'a'..=b'z' {
                    if let Some(child) = n.get(&b) {
                        let c = b as char;
                        let next_start = format!("{start}{c}");
                        writeln!(writer, "    Some(&{}),", trie_node_name(name, &next_start))
                            .expect("write");
                        nodes.push((next_start, child));
                    } else {
                        writeln!(writer, "    None,").expect("write");
                    }
                }
                writeln!(writer, "];").expect("write");
            }
            DynChild::Flat(v) => {
                let table_entries: Vec<_> = v
                    .iter()
                    .map(|(k, val)| {
                        let k = from_utf8(k).expect("valid utf8");
                        (k.to_owned(), val.clone())
                    })
                    .collect();
                write_ordered_map(writer, &children_name, value_type, &table_entries);
            }
        }
        writeln!(writer).expect("write");
    }
}

fn write_ordered_map<W: Write>(
    writer: &mut W,
    name: &str,
    value_type: &str,
    data: &[(impl AsRef<str>, impl AsRef<str>)],
) {
    let mut sorted: Vec<_> =
        data.iter().map(|(k, v)| (k.as_ref().to_owned(), v.as_ref().to_owned())).collect();
    sorted.sort_by(|a, b| UniCase::unicode(a.0.as_str()).cmp(&UniCase::unicode(b.0.as_str())));

    let mut smallest = usize::MAX;
    let mut largest = usize::MIN;

    writeln!(
        writer,
        "static {name}: OrderedMap<InsensitiveStr<'static>, {value_type}> = OrderedMap {{"
    )
    .expect("write");
    writeln!(writer, "    keys: &[").expect("write");
    for (key, _) in &sorted {
        smallest = min(smallest, key.len());
        largest = max(largest, key.len());
        writeln!(writer, "        InsensitiveStr({key:?}),").expect("write");
    }
    if largest == 0 {
        smallest = 0;
    }
    writeln!(writer, "    ],").expect("write");
    writeln!(writer, "    values: &[").expect("write");
    for (_, value) in &sorted {
        writeln!(writer, "        {value},").expect("write");
    }
    writeln!(writer, "    ],").expect("write");
    writeln!(writer, "    range: {smallest}..={largest},").expect("write");
    writeln!(writer, "}};").expect("write");
}

fn trie_node_name(prefix: &str, start: &str) -> String {
    if start.is_empty() {
        format!("{prefix}_NODE")
    } else {
        let mut start = start.to_owned();
        start.make_ascii_uppercase();
        format!("{prefix}_{start}_NODE")
    }
}

fn trie_children_name(prefix: &str, start: &str) -> String {
    if start.is_empty() {
        format!("{prefix}_CHILDREN")
    } else {
        let mut start = start.to_owned();
        start.make_ascii_uppercase();
        format!("{prefix}_{start}_CHILDREN")
    }
}

struct DynRoot<'s> {
    root: DynNode<'s>,
    unicode: Vec<(String, String)>,
    range: RangeInclusive<usize>,
}

impl<'s> DynRoot<'s> {
    fn new(data: impl Iterator<Item = (&'s str, String)>) -> Self {
        let mut overflow = Vec::new();
        let mut unicode = Vec::new();
        let mut smallest = usize::MAX;
        let mut largest = usize::MIN;
        let mut empty = None;

        for (key, value) in data {
            if key.is_empty() {
                empty = Some(value);
            } else {
                smallest = min(smallest, key.len());
                largest = max(largest, key.len());
                if key.bytes().all(|b| b.is_ascii_alphabetic()) {
                    overflow.push((key.as_bytes(), value));
                } else {
                    unicode.push((key.to_owned(), value));
                }
            }
        }

        if largest == 0 {
            smallest = 0;
        }

        Self {
            root: DynNode { children: DynChild::Flat(overflow), value: empty },
            unicode,
            range: smallest..=largest,
        }
    }

    fn burst(&mut self, limit: usize) {
        self.root.burst(limit);
    }
}

struct DynNode<'s> {
    children: DynChild<'s>,
    value: Option<String>,
}

impl DynNode<'_> {
    fn burst(&mut self, limit: usize) {
        self.children.burst(limit);
    }
}

enum DynChild<'s> {
    Nested(BTreeMap<u8, DynNode<'s>>),
    Flat(Vec<(&'s [u8], String)>),
}

impl DynChild<'_> {
    fn burst(&mut self, limit: usize) {
        match self {
            DynChild::Nested(children) => {
                for child in children.values_mut() {
                    child.burst(limit);
                }
            }
            DynChild::Flat(v) if v.len() < limit => (),
            DynChild::Flat(v) => {
                let mut old_v = Vec::new();
                swap(&mut old_v, v);
                let mut nodes = BTreeMap::new();
                for (key, value) in old_v {
                    let start = key[0].to_ascii_lowercase();
                    let node = nodes.entry(start).or_insert_with(|| DynNode {
                        children: DynChild::Flat(Vec::new()),
                        value: None,
                    });
                    let remaining = &key[1..];
                    if remaining.is_empty() {
                        node.value = Some(value);
                    } else {
                        match &mut node.children {
                            DynChild::Nested(_) => unreachable!(),
                            DynChild::Flat(v) => v.push((remaining, value)),
                        }
                    }
                }
                *self = DynChild::Nested(nodes);
                self.burst(limit);
            }
        }
    }
}
