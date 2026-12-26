//! Source language and explicit loss policy.

use std::collections::BTreeSet;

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

/// Settings visible to each reader and resolver, including during readback.
#[derive(Clone, Copy, Default)]
pub struct Rules<'a> {
    /// Standalone settings also apply to configured projects.
    pub options: TranslationOptions,
    /// Validated external signatures. Implementations stay in the templates.
    pub functions: &'a [MathFunction],
    /// Exact shared declarations whose implementations live in the template.
    pub templates: &'a [Template],
    /// External float targets selected by literal path.
    pub floats: &'a [FloatTarget],
    /// Borrow the manifest bibliography on both passes. Standalone input
    /// has no registered citations.
    pub citations: Option<&'a BTreeSet<String>>,
}

/// Options for the authored input. Readback always rejects unsupported syntax.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TranslationOptions {
    /// Whether an identifiable unsupported construct may be omitted.
    pub unsupported: UnsupportedPolicy,
    /// Preferred notation in generated Typst.
    pub typst_fraction_style: TypstFractionStyle,
    /// Pair delimiter functions with one-argument LaTeX template commands.
    /// The caller supplies those definitions outside the fragment.
    pub latex_compat: bool,
}

/// Select the return spelling of each fraction independently.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TypstFractionStyle {
    /// Use a slash for two single terms, and a call for sequences or nested fractions.
    #[default]
    Auto,
    /// Use a two-argument function call.
    Frac,
    /// Use a slash, grouping only where needed to preserve operand boundaries.
    Slash,
}

/// One reversible fixed-arity signature from the project manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MathFunction {
    /// Case-sensitive Typst identifier. Several arities can share a name.
    pub typst: String,
    /// Unique LaTeX control word without the backslash.
    pub latex: String,
    /// Number of mandatory math arguments.
    pub arity: usize,
}

/// A project-supplied pairing for one complete function declaration.
/// Only the signature is exported. Reverse translation needs the same rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    /// Full Typst declaration with no trailing line break.
    pub source: String,
    /// Identifier defined by the closure.
    pub name: String,
    /// External command name or family marker required in the template.
    pub latex: String,
    /// Accept one string argument in markup.
    pub text: bool,
}

/// One external include. Neither adapter can access its contents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FloatTarget {
    /// Typst path relative to the section.
    pub typst: String,
    /// TeX path relative to the main document.
    pub latex: String,
    /// Tables and figures use separate counters.
    pub table: bool,
    /// Whether the original call spells out its kind.
    pub explicit_kind: bool,
    /// Absent and explicit column scope differ in the source.
    pub scope: Option<String>,
}
