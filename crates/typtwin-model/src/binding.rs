//! Names and declaration identities shared by resolution and readback.

use std::sync::Arc;

use crate::Span;

/// Identity and reversible spellings of one declaration. The value is
/// deliberately absent so editing it never changes a reference.
#[derive(Debug, Eq, PartialEq)]
pub struct Binding {
    /// Logical module, empty for standalone documents.
    pub module: String,
    /// Typst identifier.
    pub typst: String,
    /// LaTeX control word without its backslash.
    pub latex: String,
}

/// Declaration or use at a particular point in source order.
#[derive(Debug)]
pub struct Name {
    /// The original identifier or control word, excluding its introducer.
    pub span: Span,
    /// Filled by the resolver independently on each side.
    pub binding: Option<Arc<Binding>>,
}

impl Name {
    /// Keep the authored spelling unresolved until the scope is known.
    pub fn new(span: Span) -> Self {
        Self {
            span,
            binding: None,
        }
    }

    /// Borrow the identity after successful resolution.
    pub fn resolved(&self) -> &Binding {
        self.binding
            .as_deref()
            .expect("names resolved before emission")
    }
}
