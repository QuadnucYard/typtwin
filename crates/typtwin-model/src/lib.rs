//! Checked locations and structure shared by the adapters and verifier.

mod binding;
mod diagnostic;
mod emission;
mod literal;
mod markup;
mod math;
mod rules;
mod source;
mod symbols;

pub use binding::{Binding, Name};
pub use diagnostic::{Diagnostic, Related, Severity};
pub use emission::Emission;
pub use literal::{
    BlockDepth, decimal, inline_code, is_integer, is_math_literal, math_punctuation,
};
pub use markup::{Float, Fragment, Item, Kind, ListItem, ListKind, Markup, Style, Value};
pub use math::{Fence, Fraction, FractionNotation, MAX_MATH_DEPTH, Math, Script};
pub use rules::{
    FloatTarget, Language, MathFunction, Rules, Template, TranslationOptions, TypstFractionStyle,
    UnsupportedPolicy,
};
pub use source::Span;
pub use symbols::{Symbol, Unary, reserved_latex};
