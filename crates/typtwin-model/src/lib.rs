//! Checked locations and structure shared by the adapters and verifier.

mod diagnostic;
mod emission;
mod literal;
mod markup;
mod math;
mod rules;
mod source;
mod symbols;

pub use diagnostic::{Diagnostic, Related, Severity};
pub use emission::Emission;
pub use literal::{decimal, inline_code, is_integer, is_math_literal};
pub use markup::{Fragment, Item, Kind, ListItem, ListKind, Markup, Style};
pub use math::{Fence, Fraction, MAX_MATH_DEPTH, Math};
pub use rules::{Language, TranslationOptions, UnsupportedPolicy};
pub use source::Span;
pub use symbols::Symbol;
