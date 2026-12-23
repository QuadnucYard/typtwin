//! Mathematical notation retained across both surface syntaxes.

use crate::{Diagnostic, Span};

/// The meaning of a formula independent of its surrounding delimiters.
#[derive(Debug)]
pub enum Math {
    /// A letter, integer, punctuation symbol or internal whitespace run.
    Literal(Span),
    /// Siblings at one level of grouping. Symbols do not impose arity.
    Sequence {
        /// Full extent, including internal spacing.
        span: Span,
        /// At least two ordered math items.
        parts: Vec<Math>,
    },
}

impl Math {
    /// Retain the complete contents of one nonempty math group.
    /// Delimiter padding belongs to the caller, never the sequence.
    pub fn sequence(span: Span, mut parts: Vec<Self>) -> Result<Self, Diagnostic> {
        if span.text().trim() != span.text() || parts.is_empty() {
            return Err(span.unsupported());
        }
        if parts.len() == 1 {
            return Ok(parts.pop().expect("one part"));
        }
        Ok(Self::Sequence { span, parts })
    }

    /// Locate a term within its original formula.
    pub fn span(&self) -> &Span {
        match self {
            Self::Literal(span) | Self::Sequence { span, .. } => span,
        }
    }
}
