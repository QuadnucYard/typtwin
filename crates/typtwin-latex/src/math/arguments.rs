//! Read complete braced math arguments at their own depth.

use typtwin_model::{Diagnostic, Fraction, MAX_MATH_DEPTH, Math, Span};

use super::sequence;
use crate::syntax::{Element, argument, locate};

/// Check arity locally so a missing operand cannot consume a sibling.
pub(super) fn call(
    source: &Span,
    call: &Element,
    nodes: &mut &[Element],
    depth: usize,
) -> Result<Math, Diagnostic> {
    let name = locate(source, call);
    if depth == MAX_MATH_DEPTH || !matches!(name.text(), r"\frac") {
        return Err(name.unsupported());
    }
    let (group, first) = operand(source, nodes, name.range().end, depth + 1)?;
    let (last, denominator) = operand(source, nodes, group.range().end, depth + 1)?;
    Ok(Math::Fraction(Box::new(Fraction {
        notation: None,
        span: name.through(&last),
        numerator: first,
        denominator,
    })))
}

/// A nested command may consume groups only inside its own operand.
fn operand(
    source: &Span,
    nodes: &mut &[Element],
    offset: usize,
    depth: usize,
) -> Result<(Span, Math), Diagnostic> {
    let (group, children) = argument(source, nodes, offset)?;
    let value = sequence(source, &children, offset + 1, depth)?;
    Ok((group, value))
}
