use crate::config::{
    FileAccess::{Read, Write},
    FilesystemConfigItem,
};
use crate::os::linux::fs::SyntheticMountTarget;
use crate::os::linux::fs::bwrap_masks::{
    apply_ancestor_masks, apply_nested_and_rootless_masks, apply_writable_binds,
};
use crate::os::linux::fs::deny_masks::expand_deny_masks;
use crate::os::linux::fs::metadata::apply_metadata_protections;
use crate::os::linux::fs::probe::probe_proc_mount_support;
use crate::os::linux::fs::symlink::canonical_target_if_symlinked;
use anyhow::{Result, bail};
use std::fs::File;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub(in crate::os::linux) struct BwrapArgs {
    pub(in crate::os::linux) args: Vec<String>,
    pub(in crate::os::linux) preserved_files: Vec<File>,
    pub(in crate::os::linux) protected_targets: Vec<PathBuf>,
    pub(in crate::os::linux) synthetic_targets: Vec<SyntheticMountTarget>,
}

pub(in crate::os::linux) fn build_bwrap_argv(
    allow: Option<&[FilesystemConfigItem]>,
    cwd: &Path,
    command: &[String],
    seccomp_fd: i32,
) -> Result<BwrapArgs> {
    let system_read_roots: &[&str] = &[
        "/bin",
        "/sbin",
        "/usr",
        "/etc",
        "/lib",
        "/lib64",
        "/nix/store",
        "/run/current-system/sw",
    ];

    let allow = allow.unwrap_or_default();
    let mut bwrap = BwrapArgs {
        args: Vec::new(),
        preserved_files: Vec::new(),
        protected_targets: Vec::new(),
        synthetic_targets: Vec::new(),
    };

    bwrap.args.extend(["--tmpfs".into(), "/".into(), "--dev".into(), "/dev".into()]);

    system_read_roots
        .iter()
        .copied()
        .filter(|root| Path::new(root).exists())
        .for_each(|root| push_bind(&mut bwrap.args, "--ro-bind", root.into()));

    let mut writable_roots: Vec<PathBuf> = Vec::new();
    allow.iter().try_for_each(|item| -> Result<()> {
        let path = item.path.strip_suffix("/**").unwrap_or(&item.path).trim_end_matches('/');
        if path.contains(['*', '?', '[', ']']) {
            bail!("unsupported glob chars in path: {}", item.path);
        }
        match item.access {
            Write => writable_roots.push(path.into()),
            Read if Path::new(path).exists() => {
                let mount = canonical_target_if_symlinked(Path::new(path))
                    .unwrap_or_else(|| PathBuf::from(path));
                push_bind(&mut bwrap.args, "--ro-bind", mount.to_string_lossy().into_owned());
            }
            _ => {}
        }
        Ok(())
    })?;

    let deny_masks = expand_deny_masks(&writable_roots, cwd)?;
    writable_roots.sort_unstable_by_key(|p| p.components().count());

    let awp: Vec<PathBuf> = writable_roots
        .iter()
        .flat_map(|root| canonical_target_if_symlinked(root).into_iter().chain([root.clone()]))
        .collect();

    apply_ancestor_masks(&mut bwrap, &deny_masks, &awp);
    apply_writable_binds(&mut bwrap.args, &writable_roots, &deny_masks, push_bind);
    apply_metadata_protections(&mut bwrap, &writable_roots, &awp, cwd)?;
    apply_nested_and_rootless_masks(&mut bwrap, &deny_masks, &awp)?;

    bwrap.args.extend([
        "--new-session".into(),
        "--die-with-parent".into(),
        "--unshare-user".into(),
        "--unshare-pid".into(),
    ]);

    if probe_proc_mount_support() {
        bwrap.args.extend(["--proc".into(), "/proc".into()]);
    }

    if let Some(p) = cwd.canonicalize().ok().filter(|p| p.as_path() != cwd) {
        bwrap.args.extend(["--chdir".into(), p.to_string_lossy().into_owned()]);
    }

    bwrap.args.extend(["--seccomp".into(), seccomp_fd.to_string()]);

    bwrap.args.push("--".into());
    bwrap.args.extend_from_slice(command);
    Ok(bwrap)
}

fn push_bind(args: &mut Vec<String>, flag: &str, path: String) {
    args.extend([flag.into(), path.clone(), path]);
}
