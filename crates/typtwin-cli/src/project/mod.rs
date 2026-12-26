//! Read exactly the selected paths and preview or export the complete verified batch.

mod export;
mod paths;

use std::{collections::BTreeMap, path::Path};

use similar::TextDiff;
use typtwin::{Batch, Language, Project};

use self::paths::Selection;
use crate::{
    diagnostic::{Failure, warnings},
    output,
};

/// Resolve both roots beside the chosen manifest. Keep configuration errors
/// and source diagnostics attached to their own authored buffers.
pub(crate) fn run(config: &Path, from: Language, out: Option<&Path>) -> Result<(), Failure> {
    let (mut selection, manifest) = Selection::new(config)?;
    let project = Project::parse(&manifest)
        .map_err(|errors| Failure::diagnostics(&errors, |_| (config.to_owned(), &manifest)))?;
    let root = project.root(from);
    let mut inputs = BTreeMap::new();
    for path in project.paths(from) {
        if let Some(input) = selection.read(root, path)? {
            inputs.insert(path, input);
        }
    }
    let batch = project.translate(from, &inputs).map_err(|errors| {
        Failure::diagnostics(&errors, |path| match path {
            Some(path) => (Path::new(root).join(path), &inputs[path]),
            None => (config.to_owned(), &manifest),
        })
    })?;
    // Each verified file corresponds to its source in manifest order.
    // Wait for the entire batch so a rejected input never leaks warnings
    // about a conversion that could not be completed.
    for (path, (_, file)) in project.paths(from).zip(batch.files()) {
        warnings(&Path::new(root).join(path), &inputs[path], file.warnings())?;
    }
    match out {
        Some(directory) => export::write(directory, &selection.base, &project, &batch),
        None => preview(&mut selection, project.root(from.other()), &batch),
    }
}

/// Delay stdout until the last counterpart was checked. A missing counterpart
/// appears as an addition and never causes a file to be created.
fn preview(selection: &mut Selection, root: &str, batch: &Batch) -> Result<(), Failure> {
    let mut diff = String::new();
    for (path, file) in batch.files() {
        let current = selection.read(root, path)?;
        if current.as_deref() == Some(file.text()) {
            continue;
        }
        let before = if current.is_some() {
            format!("a/{root}/{path}")
        } else {
            "/dev/null".into()
        };
        let after = format!("b/{root}/{path}");
        // A new empty file has no lines for similar to compare. Show its
        // addition without inventing a newline or claiming a file mode.
        if current.is_none() && file.text().is_empty() {
            diff.push_str(&format!("--- {before}\n+++ {after}\n"));
            continue;
        }
        let delta = TextDiff::from_lines(current.as_deref().unwrap_or(""), file.text());
        diff.push_str(&delta.unified_diff().header(&before, &after).to_string());
    }
    output::write(None, diff.as_bytes())
}
