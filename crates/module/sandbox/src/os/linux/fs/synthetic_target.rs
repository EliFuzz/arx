use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::os::linux::fs) enum SyntheticMountTargetKind {
    EmptyFile,
    EmptyDirectory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileIdentity {
    dev: u64,
    ino: u64,
}

impl FileIdentity {
    fn from_metadata(m: &Metadata) -> Self {
        Self { dev: m.dev(), ino: m.ino() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::os::linux) struct SyntheticMountTarget {
    path: PathBuf,
    kind: SyntheticMountTargetKind,
    pre_existing_path: Option<FileIdentity>,
}

impl SyntheticMountTarget {
    pub(in crate::os::linux::fs) fn missing(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            kind: SyntheticMountTargetKind::EmptyFile,
            pre_existing_path: None,
        }
    }

    pub(in crate::os::linux::fs) fn missing_empty_directory(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            kind: SyntheticMountTargetKind::EmptyDirectory,
            pre_existing_path: None,
        }
    }

    pub(in crate::os::linux::fs) fn preserves_pre_existing_path(&self) -> bool {
        self.pre_existing_path.is_some()
    }

    pub(in crate::os::linux::fs) fn path(&self) -> &Path {
        &self.path
    }

    pub(in crate::os::linux::fs) fn kind(&self) -> SyntheticMountTargetKind {
        self.kind
    }

    pub(in crate::os::linux::fs) fn should_remove_after_bwrap(&self, metadata: &Metadata) -> bool {
        let valid = match self.kind {
            SyntheticMountTargetKind::EmptyFile => {
                metadata.file_type().is_file() && metadata.len() == 0
            }
            SyntheticMountTargetKind::EmptyDirectory => metadata.file_type().is_dir(),
        };
        if !valid {
            return false;
        }
        match self.pre_existing_path {
            Some(id) => id != FileIdentity::from_metadata(metadata),
            None => true,
        }
    }
}
