use std::env;
use std::fmt::Write as _;
use std::fs::{metadata, write};
use std::io::ErrorKind::InvalidInput;
use std::io::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Pattern {
    pub id: u32,
    pub expression: String,
    pub flags: u32,
}

pub struct Compiler {
    patterns: Vec<Pattern>,
    include_dir: PathBuf,
    lib_dir: PathBuf,
    target: String,
}

impl Compiler {
    pub fn new(include_dir: PathBuf, lib_dir: PathBuf, target: String) -> Self {
        Self { patterns: Vec::new(), include_dir, lib_dir, target }
    }

    pub fn add(&mut self, pattern: Pattern) -> &mut Self {
        self.patterns.push(pattern);
        self
    }

    pub fn extend(&mut self, patterns: impl IntoIterator<Item = Pattern>) -> &mut Self {
        self.patterns.extend(patterns);
        self
    }

    pub fn compile_to(&self, out_dir: &Path, database_filename: &str) -> Result<PathBuf> {
        if self.patterns.is_empty() {
            return Err(Error::new(InvalidInput, "compiler requires at least one pattern"));
        }
        if u32::try_from(self.patterns.len()).is_err() {
            return Err(Error::new(InvalidInput, "pattern count exceeds Vectorscan limit"));
        }

        let count = self.patterns.len();
        let source = generate_source(&self.patterns);

        let src = out_dir.join(format!("{database_filename}.precompile.c"));
        let bin = out_dir.join(format!("{database_filename}.precompile"));
        let dst = out_dir.join(database_filename);
        write(&src, source)?;

        let cc = env::var("HOST_CC").or_else(|_| env::var("CC")).unwrap_or_else(|_| "cc".into());
        let mut cmd = Command::new(&cc);
        cmd.arg(&src)
            .arg("-O2")
            .arg("-o")
            .arg(&bin)
            .arg(format!("-I{}", self.include_dir.display()))
            .arg(format!("-L{}", self.lib_dir.display()))
            .arg("-lhs");
        if self.target.contains("apple") {
            cmd.arg("-lc++");
        } else if !self.target.contains("msvc") {
            cmd.arg("-lstdc++");
        }
        cmd.arg("-lm").arg("-lpthread");
        if !cmd.status()?.success() {
            return Err(Error::other(format!(
                "failed to compile Hyperscan precompiler ({count} patterns)"
            )));
        }
        if !Command::new(&bin).arg(&dst).status()?.success() {
            return Err(Error::other("Hyperscan precompiler failed"));
        }
        if metadata(&dst).map(|m| m.len()).unwrap_or(0) == 0 {
            return Err(Error::other(format!("`{}` is empty", dst.display())));
        }
        Ok(dst)
    }
}

fn generate_source(patterns: &[Pattern]) -> String {
    let count = patterns.len();
    let mut expressions = String::new();
    let mut flags = String::new();
    let mut ids = String::new();
    for pattern in patterns {
        expressions.push_str("    \"");
        for byte in pattern.expression.as_bytes() {
            match *byte {
                b'\\' => expressions.push_str("\\\\"),
                b'"' => expressions.push_str("\\\""),
                0x20..=0x7e => expressions.push(*byte as char),
                other => write!(expressions, "\\x{other:02x}\"\"").unwrap(),
            }
        }
        expressions.push_str("\",\n");
        writeln!(flags, "    {}u,", pattern.flags).unwrap();
        writeln!(ids, "    {}u,", pattern.id).unwrap();
    }

    format!(
        r#"#include <hs/hs.h>
#include <stdio.h>
#include <stdlib.h>
static const char *const P[{count}] = {{
{expressions}}};
static const unsigned int F[{count}] = {{
{flags}}};
static const unsigned int I[{count}] = {{
{ids}}};
int main(int argc, char **argv) {{
    if (argc != 2) return 2;
    hs_database_t *db = NULL; hs_compile_error_t *e = NULL;
    if (hs_compile_multi(P, F, I, {count}, HS_MODE_BLOCK, NULL, &db, &e) != HS_SUCCESS) {{
        fprintf(stderr, "hs_compile_multi: %s\n", e ? e->message : "?"); return 1;
    }}
    char *bytes = NULL; size_t len = 0;
    if (hs_serialize_database(db, &bytes, &len) != HS_SUCCESS) return 1;
    FILE *o = fopen(argv[1], "wb");
    if (!o || fwrite(bytes, 1, len, o) != len) return 1;
    fclose(o); free(bytes); hs_free_database(db); return 0;
}}
"#
    )
}
