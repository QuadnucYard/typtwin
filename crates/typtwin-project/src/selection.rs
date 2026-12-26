//! Validate logical paths and pair the selected stems in manifest order.

use std::{collections::BTreeSet, ops::Range};

use toml_edit::Array;
use typtwin_model::{Diagnostic, Language, Span};

use crate::invalid;

/// The two root-relative paths derived from one validated stem.
#[derive(Debug)]
pub struct Pair {
    /// Original TOML value, used to locate a missing input.
    pub origin: Span,
    /// Module identity shared by both spellings of a local declaration.
    pub stem: String,
    /// Typst path with the source extension.
    typst: String,
    /// LaTeX path with the source extension.
    latex: String,
}

impl Pair {
    /// Select the path under the requested language root.
    pub fn path(&self, language: Language) -> &str {
        match language {
            Language::Typst => &self.typst,
            Language::Latex => &self.latex,
        }
    }
}

/// Pair each selected stem once across the two language roots.
pub(super) fn pairs(
    entries: &Array,
    locate: impl Fn(Option<Range<usize>>) -> Span,
) -> Result<Vec<Pair>, Diagnostic> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    for value in entries {
        let origin = locate(value.span());
        let stem = value
            .as_str()
            .filter(|s| portable(s))
            .ok_or_else(|| invalid(&origin, "invalid fragment stem"))?;
        let key = stem.to_ascii_lowercase();
        if matches!(key.as_str(), "main" | "layout" | "template") {
            return Err(invalid(
                &origin,
                "main documents and templates are unmanaged",
            ));
        }
        if !seen.insert(key) {
            return Err(invalid(&origin, "duplicate or case-colliding stem"));
        }
        files.push(Pair {
            origin,
            stem: stem.into(),
            typst: format!("{stem}.typ"),
            latex: format!("{stem}.tex"),
        });
    }
    Ok(files)
}

/// Restrict the first manifest profile to unambiguous components on both
/// platforms. Dots could supply an extension, traversal or a state directory.
pub(super) fn portable(path: &str) -> bool {
    path.split('/').all(|component| {
        !component.is_empty()
            && component
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            && !device(component)
    })
}

/// Windows reserves device names even when a file extension is present.
fn device(component: &str) -> bool {
    let upper = component.to_ascii_uppercase();
    matches!(upper.as_str(), "NUL" | "CON" | "AUX" | "PRN")
        || matches!(
            upper.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        )
}

/// Compare whole path components so sibling prefixes remain independent.
pub(super) fn overlaps(a: &str, b: &str) -> bool {
    a.split('/')
        .zip(b.split('/'))
        .all(|(a, b)| a.eq_ignore_ascii_case(b))
}
