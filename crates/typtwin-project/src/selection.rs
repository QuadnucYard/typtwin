//! Validate logical paths and pair the selected stems in manifest order.

use std::{collections::BTreeSet, ops::Range, path::PathBuf};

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
    /// Shared declarations precede every content fragment.
    pub definition: bool,
    /// Canonical wildcard module relative to the content file, when selected.
    pub import: Option<String>,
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

/// Case-insensitive logical paths for checking external float registrations.
/// A registration is available in every section, including nested ones.
#[derive(Default)]
pub(super) struct SelectedPaths {
    /// Keep the root so a parent step can lead back into the same tree.
    typst: BTreeSet<PathBuf>,
    /// Only fragments can contain float calls.
    sections: BTreeSet<PathBuf>,
    /// TeX resolves every input from the main document at the root.
    latex: BTreeSet<String>,
}

impl SelectedPaths {
    /// Index both file roles without opening any selected or external file.
    pub(super) fn new(typst_root: &str, files: &[Pair]) -> Self {
        let root = PathBuf::from(typst_root.to_ascii_lowercase());
        let mut selected = Self::default();
        for file in files {
            let path = root.join(file.typst.to_ascii_lowercase());
            if !file.definition {
                selected
                    .sections
                    .insert(path.parent().expect("rooted section").into());
            }
            selected.typst.insert(path);
            selected.latex.insert(file.latex.to_ascii_lowercase());
        }
        selected
    }

    /// Resolve the one optional parent component allowed by the float grammar.
    pub(super) fn includes_typst(&self, path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        self.sections.iter().any(|section| {
            let target = match path.strip_prefix("../") {
                Some(rest) => section.parent().expect("section under root").join(rest),
                None => section.join(&path),
            };
            self.typst.contains(&target)
        })
    }

    /// Match the entire root-relative input, including its extension.
    pub(super) fn includes_latex(&self, path: &str) -> bool {
        self.latex.contains(&path.to_ascii_lowercase())
    }
}

/// Assign one identity to both paths. Process shared definitions first
/// so every fragment gets its own relative import of the same module.
pub(super) fn pairs(
    definitions: &Array,
    entries: &Array,
    locate: impl Fn(Option<Range<usize>>) -> Span,
) -> Result<Vec<Pair>, Diagnostic> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    let mut shared = None;
    for (definition, value) in definitions
        .iter()
        .map(|v| (true, v))
        .chain(entries.iter().map(|v| (false, v)))
    {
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
        let import = shared.map(|module| relative_import(stem, module));
        if definition {
            shared = Some(stem);
        }
        files.push(Pair {
            definition,
            import,
            origin,
            stem: stem.into(),
            typst: format!("{stem}.typ"),
            latex: format!("{stem}.tex"),
        });
    }
    Ok(files)
}

/// Find a literal relative module path without consulting the filesystem.
/// Compare directories only so the definition basename remains a filename.
fn relative_import(stem: &str, module: &str) -> String {
    let mut directories: Vec<_> = stem.split('/').collect();
    directories.pop();
    let target: Vec<_> = module.split('/').collect();
    let common = directories
        .iter()
        .zip(&target[..target.len() - 1])
        .take_while(|(a, b)| a == b)
        .count();
    format!(
        "{}{}.typ",
        "../".repeat(directories.len() - common),
        target[common..].join("/")
    )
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

#[cfg(test)]
mod tests {
    use super::relative_import;

    #[test]
    fn imports_share_only_the_common_directory_prefix() {
        assert_eq!(relative_import("chapters/one", "chapters/defs"), "defs.typ");
        assert_eq!(relative_import("a/b/one", "a/c/defs"), "../c/defs.typ");
    }
}
