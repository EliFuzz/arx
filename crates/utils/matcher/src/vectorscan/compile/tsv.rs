use std::fs::{read_dir, read_to_string};
use std::io::ErrorKind::InvalidData;
use std::io::{Error, Result};
use std::path::Path;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct TsvRow {
    pub line_number: usize,
    pub fields: Vec<String>,
}

impl TsvRow {
    pub fn get(&self, index: usize) -> Result<&str> {
        self.fields.get(index).map(String::as_str).ok_or_else(|| {
            Error::new(
                InvalidData,
                format!("missing column {index} at TSV line {}", self.line_number),
            )
        })
    }
}

pub fn read_tsv_file(path: &Path, column_count: usize) -> Result<Vec<TsvRow>> {
    println!("cargo:rerun-if-changed={}", path.display());
    read_to_string(path)?
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.is_empty())
        .map(|(index, line)| parse_row(path, index + 1, line, column_count))
        .collect()
}

pub fn read_tsv_dir(dir: &Path, column_count: usize) -> Result<Vec<TsvRow>> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<PathBuf> =
        read_dir(dir)?.map(|entry| entry.map(|e| e.path())).collect::<Result<_>>()?;
    entries.sort();
    let mut rows = Vec::new();
    for path in entries {
        match path.extension().and_then(|s| s.to_str()) == Some("tsv") {
            false => continue,
            true => rows.extend(read_tsv_file(&path, column_count)?),
        }
    }
    Ok(rows)
}

fn parse_row(path: &Path, line_number: usize, line: &str, column_count: usize) -> Result<TsvRow> {
    let fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
    if fields.len() != column_count {
        return Err(invalid_data(format!(
            "`{}:{line_number}` expected {column_count} columns, got {}",
            path.display(),
            fields.len()
        )));
    }
    for field in &fields {
        if field.is_empty() || field.as_bytes().contains(&0) {
            return Err(invalid_data(format!(
                "`{}:{line_number}` has empty or NUL-containing field",
                path.display()
            )));
        }
    }
    Ok(TsvRow { line_number, fields })
}

fn invalid_data(message: String) -> Error {
    Error::new(InvalidData, message)
}
