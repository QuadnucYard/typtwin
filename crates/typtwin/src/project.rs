//! In-memory configured conversion with no partial output on failure.

mod references;
#[cfg(test)]
mod tests;

use std::{borrow::Borrow, collections::BTreeMap};

use references::Index;
pub use references::{Reference, Target};
use typtwin_model::Rules;
use typtwin_project::Manifest;
use typtwin_resolve::Module;

use crate::{Diagnostics, FragmentOutput, Language, Scopes, translate};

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
    /// Only the selected definitions enter each fragment scope. Extra buffers are ignored.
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
        let mut index = Index::default();
        let mut errors = Vec::new();
        let mut shared = Scopes::default();
        let rules = self.rules();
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
            let module = if pair.definition {
                Module::Shared(&pair.stem)
            } else {
                Module::Local(&pair.stem)
            };
            // A failed module cannot leak declarations into later files.
            // Each fragment starts from just the verified shared scope.
            let mut scopes = shared.clone();
            match translate(
                from,
                input.as_ref(),
                rules,
                module,
                pair.import.as_deref(),
                &mut scopes,
            ) {
                Ok((mut output, authored)) => {
                    index.record(path, &authored.body);
                    for warning in &mut output.warnings {
                        warning.path = Some(path.into());
                    }
                    if pair.definition {
                        shared = scopes;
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
        Ok(Batch {
            files,
            references: index.finish()?,
        })
    }
    /// Borrow the same immutable settings for every fragment and its readback.
    fn rules(&self) -> Rules<'_> {
        Rules {
            options: self.0.options,
            functions: &self.0.functions,
            templates: &self.0.templates,
            floats: &self.0.floats,
            citations: Some(&self.0.citations),
        }
    }
}

/// Verified target files in manifest order, available only as a complete batch.
#[derive(Debug)]
pub struct Batch {
    /// Resolved uses in source order, including forward and external keys.
    references: Vec<Reference>,
    /// Relative paths and verified contents for preview or export.
    files: Vec<(String, FragmentOutput)>,
}

impl Batch {
    /// Inspect reference targets without rereading inputs or scanning templates.
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// Borrow target paths relative to the destination and their verified text.
    pub fn files(&self) -> impl ExactSizeIterator<Item = (&str, &FragmentOutput)> {
        self.files
            .iter()
            .map(|(path, output)| (path.as_str(), output))
    }
}
