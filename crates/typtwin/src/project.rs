//! In-memory configured conversion with no partial output on failure.

#[cfg(test)]
mod tests;

use std::{borrow::Borrow, collections::BTreeMap};

use typtwin_project::Manifest;
use typtwin_resolve::Module;

use crate::{Diagnostics, FragmentOutput, Language, translate};

/// Validated manifest selection. Paths always use forward slashes.
#[derive(Debug)]
pub struct Project(Manifest);

impl Project {
    /// Parse a version 1 manifest with no filesystem access.
    ///
    /// # Errors
    ///
    /// Invalid settings, unsafe paths and duplicate stems are located in the
    /// original manifest. The caller must separately check physical aliases.
    pub fn parse(text: &str) -> Result<Self, Diagnostics> {
        Manifest::parse(text).map(Self).map_err(|error| vec![error])
    }

    /// Directory of one language tree relative to the manifest.
    pub fn root(&self, language: Language) -> &str {
        self.0.root(language)
    }

    /// Selected paths relative to the given root, in matching order on both sides.
    pub fn paths(&self, language: Language) -> impl ExactSizeIterator<Item = &str> {
        self.0.files.iter().map(move |file| file.path(language))
    }

    /// Translate only selected buffers, keyed by the paths from [Self::paths].
    /// Each fragment has its own scope. Extra buffers are ignored.
    ///
    /// # Errors
    ///
    /// Missing buffers point to their manifest entries. Source errors carry a
    /// root-relative path. Any failure withholds the complete batch.
    pub fn translate(
        &self,
        from: Language,
        inputs: &BTreeMap<impl Ord + Borrow<str>, impl AsRef<str>>,
    ) -> Result<Batch, Diagnostics> {
        let mut files = Vec::new();
        let mut errors = Vec::new();
        let rules = self.0.options;
        for pair in &self.0.files {
            let path = pair.path(from);
            let Some(input) = inputs.get(path) else {
                errors.push(pair.origin.error(
                    "E_MISSING",
                    "missing selected source",
                    "supply the selected buffer",
                ));
                continue;
            };
            // Each reader gets a fresh scope, even if a sibling used the same name.
            let module = Module::Local(&pair.stem);
            match translate(from, input.as_ref(), rules, module) {
                Ok(mut output) => {
                    for warning in &mut output.warnings {
                        warning.path = Some(path.into());
                    }
                    files.push((pair.path(from.other()).to_owned(), output));
                }
                Err(mut error) => {
                    error.path = Some(path.into());
                    errors.push(error);
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Batch { files })
    }
}

/// Verified target files in manifest order, available only as a complete batch.
#[derive(Debug)]
pub struct Batch {
    /// Relative paths and verified contents for preview or export.
    files: Vec<(String, FragmentOutput)>,
}

impl Batch {
    /// Borrow target paths relative to the destination and their verified text.
    pub fn files(&self) -> impl ExactSizeIterator<Item = (&str, &FragmentOutput)> {
        self.files
            .iter()
            .map(|(path, output)| (path.as_str(), output))
    }
}
