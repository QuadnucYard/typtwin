//! Export a complete batch under a fresh root, never into either source tree.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf, absolute},
};

use typtwin::{Batch, Language, Project};

use super::paths::linked;
use crate::{diagnostic::Failure, output};

/// Validate the full destination before creating even a parent directory.
/// Every batch path is relative, unique and validated by the project library.
pub(super) fn write(
    out: &Path,
    base: &Path,
    project: &Project,
    batch: &Batch,
) -> Result<(), Failure> {
    let destination = directory(out)?;
    for protected in [
        project.root(Language::Typst),
        project.root(Language::Latex),
        ".typtwin",
    ] {
        let tree = directory(&base.join(protected))?;
        // Compare complete components, including missing tails on a
        // case-insensitive filesystem. Neither path may contain the other.
        if tree
            .components()
            .zip(destination.components())
            .all(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()))
        {
            return Err(Failure::invalid(
                "export overlaps a project tree or .typtwin",
            ));
        }
    }
    match fs::read_dir(&destination) {
        Ok(mut entries) => {
            if entries
                .next()
                .transpose()
                .map_err(|err| Failure::io(out, err))?
                .is_some()
            {
                return Err(Failure::invalid("export directory must be empty"));
            }
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(Failure::io(out, err)),
    }
    for (name, file) in batch.files() {
        let path = destination.join(name);
        let parent = path.parent().expect("validated relative target");
        fs::create_dir_all(parent).map_err(|err| Failure::io(parent, err))?;
        // Refuse a redirected or concurrently created target. No existing
        // file can be truncated even if the initial directory check is stale.
        if directory(parent)? != parent {
            return Err(Failure::invalid("export parent changed during conversion"));
        }
        output::write(Some(&path), file.text().as_bytes())?;
    }
    Ok(())
}

/// Resolve the nearest existing ancestor and retain the uncreated suffix.
/// Inspect links before following any of them, including dangling aliases.
fn directory(path: &Path) -> Result<PathBuf, Failure> {
    let absolute = absolute(path).map_err(|err| Failure::io(path, err))?;
    let mut existing = None;
    let mut missing = Vec::new();
    for ancestor in absolute.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if linked(&meta) || !meta.is_dir() => {
                return Err(Failure::invalid(format!(
                    "{}: expected a directory without links",
                    path.display()
                )));
            }
            Ok(_) => {
                existing.get_or_insert(ancestor);
            }
            Err(err) if err.kind() == ErrorKind::NotFound && existing.is_none() => {
                missing.push(
                    ancestor
                        .file_name()
                        .ok_or_else(|| Failure::invalid("ambiguous export path"))?,
                );
            }
            Err(err) => return Err(Failure::io(path, err)),
        }
    }
    let parent = existing.ok_or_else(|| Failure::invalid("missing filesystem root"))?;
    let mut resolved = fs::canonicalize(parent).map_err(|err| Failure::io(parent, err))?;
    resolved.extend(missing.into_iter().rev());
    Ok(resolved)
}
