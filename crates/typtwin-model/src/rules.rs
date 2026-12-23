//! Source language and explicit loss policy.

/// The language of an input buffer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    /// Typst markup, parsed without evaluating it.
    Typst,
    /// LaTeX source, parsed without expanding macros.
    Latex,
}

impl Language {
    /// The target language when translating this input.
    pub fn other(self) -> Self {
        match self {
            Self::Typst => Self::Latex,
            Self::Latex => Self::Typst,
        }
    }
}

/// Handling of unsupported syntax with known, complete boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UnsupportedPolicy {
    /// Withhold the translation.
    #[default]
    Error,
    /// Omit the construct and report its exact extent.
    Drop,
}

/// Options for the authored input. Readback always rejects unsupported syntax.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TranslationOptions {
    /// Whether an identifiable unsupported construct may be omitted.
    pub unsupported: UnsupportedPolicy,
}
