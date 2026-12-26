//! Resolve literal keys across the selected source buffers after verification.

use std::{collections::BTreeMap, ops::Range};

use typtwin_model::{Kind, Markup, Span, Value};

use crate::Diagnostics;

/// One authored use, located in a selected input file.
#[derive(Debug, PartialEq, Eq)]
pub struct Reference {
    /// Root-relative input path.
    pub path: String,
    /// Original literal key, excluding syntax.
    pub key: String,
    /// Half-open UTF-8 byte range of the key in the source.
    pub range: Range<usize>,
    /// Target determined from the manifest and selected labels.
    pub target: Target,
}

/// A reference cannot imply a request to open an unselected file.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// A unique label inside the selection.
    Label {
        /// Root-relative source path, possibly the referring file itself.
        path: String,
        /// Half-open UTF-8 byte range of the declared key.
        range: Range<usize>,
    },
    /// A bibliography key declared by the manifest.
    Citation,
    /// A key with no selected owner, left to the surrounding document.
    External,
}

/// Delay decisions until all fragments have supplied their labels.
/// Store spans only during conversion so the result need not own input buffers.
#[derive(Default)]
pub(super) struct Index<'a> {
    /// A repeated key in independent sections has multiple potential owners.
    owners: BTreeMap<String, Vec<(&'a str, Range<usize>)>>,
    /// Uses retain their order in the original manifest and file.
    uses: Vec<(&'a str, Span, bool)>,
}

impl<'a> Index<'a> {
    /// Record parsed constructs only. A key inside a comment or raw span
    /// must never become a target or an active use.
    pub(super) fn record(&mut self, path: &'a str, body: &Markup) {
        for item in &body.0 {
            match &item.kind {
                Kind::Float(float) => {
                    self.label(path, &float.label);
                    self.record(path, &float.caption);
                }
                Kind::Heading { label, title, .. } => {
                    if let Some(key) = label {
                        self.label(path, key);
                    }
                    self.record(path, title);
                }
                Kind::Reference { key, citation } => {
                    self.uses
                        .push((path, key.clone(), citation.expect("resolved reference")))
                }
                Kind::Define {
                    value: Value::Content(inner),
                    ..
                }
                | Kind::Styled(_, inner) => self.record(path, inner),
                Kind::List(_, items) => {
                    for entry in items {
                        self.record(path, &entry.body);
                    }
                }
                _ => {}
            }
        }
    }

    /// Index the exact key rather than its surrounding label delimiters.
    fn label(&mut self, path: &'a str, key: &Span) {
        self.owners
            .entry(key.text().to_owned())
            .or_default()
            .push((path, key.range()));
    }

    /// A use with multiple selected targets would depend on a guess about
    /// document assembly. Reject it even if one owner is in the same file.
    pub(super) fn finish(self) -> Result<Vec<Reference>, Diagnostics> {
        let mut resolved = Vec::with_capacity(self.uses.len());
        for (path, key, citation) in self.uses {
            let target = match self.owners.get(key.text()).map(Vec::as_slice) {
                _ if citation => Target::Citation,
                None => Target::External,
                Some([(owner, range)]) => Target::Label {
                    path: (*owner).into(),
                    range: range.clone(),
                },
                Some(_) => {
                    let mut error = key.error(
                        "E_AMBIGUOUS",
                        "multiple selected labels match this reference",
                        "give the target a unique key",
                    );
                    error.path = Some(path.into());
                    return Err(vec![error]);
                }
            };
            resolved.push(Reference {
                path: path.into(),
                key: key.text().into(),
                range: key.range(),
                target,
            });
        }
        Ok(resolved)
    }
}
