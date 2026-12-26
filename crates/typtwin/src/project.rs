//! Inspect a configured project without accessing either source tree.

use typtwin_project::Manifest;

use crate::{Diagnostics, Language};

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
}
