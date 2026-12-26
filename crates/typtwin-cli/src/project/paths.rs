//! Enforce physical containment in addition to the library's logical checks.

use std::{
    collections::HashSet,
    fs::{self, File, Metadata},
    io::ErrorKind,
    path::{Path, PathBuf},
};

use same_file::Handle;

use crate::{diagnostic::Failure, input};

/// One manifest directory and all physical files already read in the batch.
pub(super) struct Selection {
    /// Canonical parent of the explicitly selected configuration.
    pub(super) base: PathBuf,
    /// Keep handles alive to detect hard links even between the two roots.
    seen: HashSet<Handle>,
}

impl Selection {
    /// Establish one location for both language trees.
    pub(super) fn new(config: &Path) -> Result<(Self, String), Failure> {
        let parent = config
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let base = fs::canonicalize(parent).map_err(|err| Failure::io(parent, err))?;
        let metadata = fs::symlink_metadata(config).map_err(|err| Failure::io(config, err))?;
        if linked(&metadata) || !metadata.is_file() {
            return Err(Failure::invalid(
                "expected a regular manifest without links",
            ));
        }
        let file = File::open(config).map_err(|err| Failure::io(config, err))?;
        let manifest = input::read(config, &file)?;
        let handle = Handle::from_file(file).map_err(|err| Failure::io(config, err))?;
        Ok((
            Self {
                base,
                seen: HashSet::from([handle]),
            },
            manifest,
        ))
    }

    /// Read a validated relative path once. Reject links at every component,
    /// including dangling links which would look absent if followed.
    pub(super) fn read(&mut self, root: &str, path: &str) -> Result<Option<String>, Failure> {
        let relative = Path::new(root).join(path);
        let mut full = self.base.clone();
        let mut parts = relative.components().peekable();
        while let Some(part) = parts.next() {
            full.push(part);
            let metadata = match fs::symlink_metadata(&full) {
                Ok(metadata) => metadata,
                Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
                Err(err) => return Err(Failure::io(&relative, err)),
            };
            if linked(&metadata) {
                return Err(Failure::invalid(format!(
                    "{}: symbolic links are not supported",
                    relative.display()
                )));
            }
            if parts.peek().is_none() && !metadata.is_file() {
                return Err(Failure::invalid(format!(
                    "{}: expected a regular file",
                    relative.display()
                )));
            }
        }
        let file = File::open(full).map_err(|err| Failure::io(&relative, err))?;
        let text = input::read(&relative, &file)?;
        let handle = Handle::from_file(file).map_err(|err| Failure::io(&relative, err))?;
        if !self.seen.insert(handle) {
            return Err(Failure::invalid(format!(
                "{}: physical file alias",
                relative.display()
            )));
        }
        Ok(Some(text))
    }
}

/// Reject Unix symlinks and Windows reparse points, including junctions.
pub(super) fn linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}
