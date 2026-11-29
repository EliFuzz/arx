use crate::config::{
    FileAccess::{Read, Write},
    FilesystemConfig,
};
use crate::os::macos::fs::normalize_paths;
use crate::os::macos::utils::escape;
use crate::os::unix::fs::cwd_denies;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub(in crate::os::macos) async fn sbpl_fs_build(
    filesystem: Option<&FilesystemConfig>,
    cwd: &Path,
) -> Result<String> {
    const HEADER: &str = r#"
  (deny file-read*)
  (allow file-read-data (literal "/"))
  (allow file-read*
    (subpath "/usr")
    (subpath "/bin")
    (subpath "/sbin")
    (subpath "/System")
    (subpath "/Library")
    (subpath "/etc")
    (subpath "/private/etc")
    (subpath "/private/var/db/dyld")
    (subpath "/private/var/db/timezone")
    (subpath "/opt")
    (subpath "/var")
    (subpath "/private/var")
  )
  (allow file-read-metadata (vnode-type DIRECTORY))
  (deny file-write*)
  (deny file-write-unlink)
  (deny file-write-create)
"#;
    const FOOTER: &str = r#"
  (allow file-ioctl (literal "/dev/null"))
  (allow file-ioctl (literal "/dev/zero"))
  (allow file-ioctl (literal "/dev/random"))
  (allow file-ioctl (literal "/dev/urandom"))
  (allow file-ioctl (literal "/dev/dtracehelper"))
  (allow file-ioctl (literal "/dev/tty"))
  (allow file-ioctl file-read-data file-write-data
    (require-all
      (literal "/dev/null")
      (vnode-type CHARACTER-DEVICE)
    )
  )
"#;

    let mut parts: Vec<String> = Vec::new();
    parts.push(HEADER.to_owned());

    let normalized = normalize_paths(filesystem.and_then(|fs| fs.allow.as_deref()), cwd).await?;
    let allow = normalized.as_deref().unwrap_or(&[]);
    let write_ops = ["file-write*", "file-write-unlink", "file-write-create"];

    for item in allow {
        match item.access {
            Read => parts.push(rule("allow", "file-read*", &item.path)),
            Write => {
                for op in ["file-read*"].iter().chain(write_ops.iter()) {
                    parts.push(rule("allow", op, &item.path));
                }
                parts.push(ancestor_move_denies(&item.path));
            }
        };
    }

    parts.push(FOOTER.to_owned());
    parts.push(mandatory_deny(cwd));

    Ok(parts.join(""))
}

fn mandatory_deny(cwd: &Path) -> String {
    cwd_denies(cwd).into_iter().map(|path| deny_path(&path)).collect()
}

fn deny_path(path: &str) -> String {
    rule("deny", "file-write*", path) + &move_deny(path)
}

fn move_deny(path: &str) -> String {
    rule("deny", "file-write-unlink file-write-create", path) + &ancestor_move_denies(path)
}

fn ancestor_move_denies(path: &str) -> String {
    let mut sbpl = String::new();
    let base = if contains_glob_chars(path) {
        let end = path.find(|c: char| "*?[]".contains(c)).unwrap_or(path.len());
        let prefix = path[..end].trim_end_matches('/');
        if prefix.is_empty() {
            return sbpl;
        }
        PathBuf::from(prefix)
    } else {
        match Path::new(path).parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
            _ => return sbpl,
        }
    };
    for ancestor in base.ancestors().take_while(|p| *p != Path::new("/")) {
        sbpl.push_str(&filtered_rule(
            "deny",
            "file-write-unlink file-write-create",
            "literal",
            &ancestor.to_string_lossy(),
        ));
    }
    sbpl
}

fn rule(action: &str, operation: &str, path: &str) -> String {
    if let Some(base) = path.strip_suffix("/**") {
        let base = base.trim_end_matches('/');
        if !contains_glob_chars(base) {
            return filtered_rule(action, operation, "subpath", base);
        }
    }
    if contains_glob_chars(path) {
        return filtered_rule(action, operation, "regex", &glob_regex(path));
    }
    filtered_rule(action, operation, "literal", path.trim_end_matches('/'))
}

fn contains_glob_chars(path: &str) -> bool {
    path.contains(['*', '?', '[', ']'])
}

fn glob_regex(glob: &str) -> String {
    let mut out = String::from("^");
    let mut chars = glob.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                if chars.peek() == Some(&'/') {
                    chars.next();
                    out.push_str("(.*/)?");
                } else {
                    out.push_str(".*");
                }
            }
            '*' => out.push_str("[^/]*"),
            '?' => out.push_str("[^/]"),
            '.' | '^' | '$' | '+' | '{' | '}' | '(' | ')' | '|' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push('$');
    out
}

fn filtered_rule(action: &str, operation: &str, filter: &str, path: &str) -> String {
    format!("({action} {operation} ({filter} \"{}\"))\n", escape(path))
}
