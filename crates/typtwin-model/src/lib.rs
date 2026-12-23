//! Checked locations and structure shared by the adapters and verifier.

mod diagnostic;
mod emission;
mod literal;
mod markup;
mod rules;
mod source;

pub use diagnostic::{Diagnostic, Related, Severity};
pub use emission::Emission;
pub use literal::inline_code;
pub use markup::{Fragment, Item, Kind, ListItem, ListKind, Markup, Style};
pub use rules::{Language, TranslationOptions, UnsupportedPolicy};
pub use source::Span;
