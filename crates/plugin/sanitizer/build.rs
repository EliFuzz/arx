use ErrorKind::InvalidInput;
use std::fs;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

use utils_matcher::vectorscan::compile::{
    Compiler, Pattern, TsvRow, escape_rust_string, read_tsv_dir, vectorscan_dirs,
};

const RULES_DIR: &str = "src/rules";
const DATABASE_FILENAME: &str = "sanitizer.bin";
const METADATA_FILENAME: &str = "sanitizer.rs";
const PATTERN_FLAGS: u32 = 0;
const TSV_COLUMN_COUNT: usize = 3;

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=build.rs");

    let manifest_dir = PathBuf::from(env("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env("OUT_DIR"));
    let target = env("TARGET");

    let rows = read_tsv_dir(&manifest_dir.join(RULES_DIR), TSV_COLUMN_COUNT)?;
    write_metadata(&out_dir.join(METADATA_FILENAME), &rows)?;
    compile_database(&out_dir, &rows, target)?;
    Ok(())
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("`{name}` must be set in the environment"))
}

fn write_metadata(path: &Path, rows: &[TsvRow]) -> Result<()> {
    let mut rules = String::new();
    let mut patterns = String::new();
    for row in rows {
        rules.push_str(&format!(
            "    RuleMetadata {{ placeholder: {} }},\n",
            escape_rust_string(row.get(0)?),
        ));
        patterns.push_str(&format!("    {},\n", escape_rust_string(row.get(2)?)));
    }
    let count = rows.len();
    fs::write(
        path,
        format!(
            "pub struct RuleMetadata {{ pub placeholder: &'static str }}\n\
             pub static RULES: [RuleMetadata; {count}] = [\n{rules}];\n\
             pub static PATTERNS: [&str; {count}] = [\n{patterns}];\n"
        ),
    )
}

fn compile_database(out_dir: &Path, rows: &[TsvRow], target: String) -> Result<()> {
    let (include_dir, lib_dir) = vectorscan_dirs();
    let patterns = rows
        .iter()
        .enumerate()
        .map(|(index, row)| make_pattern(index, row))
        .collect::<Result<Vec<_>>>()?;
    let mut compiler = Compiler::new(include_dir, lib_dir, target);
    compiler.extend(patterns);
    compiler.compile_to(out_dir, DATABASE_FILENAME)?;
    Ok(())
}

fn make_pattern(index: usize, row: &TsvRow) -> Result<Pattern> {
    let id = u32::try_from(index)
        .map_err(|_| Error::new(InvalidInput, "rule count exceeds Vectorscan id limit"))?;
    Ok(Pattern { id, expression: row.get(2)?.to_owned(), flags: PATTERN_FLAGS })
}
