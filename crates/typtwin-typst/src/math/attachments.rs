//! Handle the structural grouping shared by slash fractions and scripts.

use typtwin_model::{Diagnostic, Fraction, FractionNotation, Math, Span};

use super::{implicit_call, sequence};
use crate::syntax::{Node, Syntax, locate};

/// Respect Typst's grouping and precedence. Nested slashes live in
/// their own MathFrac nodes, so only a direct slash can split this pair.
pub(super) fn slash(source: &Span, node: &Node<'_>, depth: usize) -> Result<Math, Diagnostic> {
    let span = locate(source, node);
    let children: Vec<_> = node.children().collect();
    let Some(index) = children.iter().position(|n| n.kind() == Syntax::Slash) else {
        return Err(span.unsupported());
    };
    let (left, right) = children.split_at(index);
    let (left, before) = match left {
        [nodes @ .., gap] if gap.kind() == Syntax::Space => (nodes, Some(gap)),
        _ => (left, None),
    };
    let (right, after) = match &right[1..] {
        [gap, nodes @ ..] if gap.kind() == Syntax::Space => (nodes, Some(gap)),
        nodes => (nodes, None),
    };
    let mut canonical = true;
    for gap in [before, after] {
        let text = gap.map(|n| locate(source, n));
        match text.as_ref().map(Span::text) {
            Some(" ") => {}
            Some(s) if !s.bytes().all(|b| matches!(b, b' ' | b'\t')) => {
                return Err(span.unsupported());
            }
            _ => canonical = false,
        }
    }
    let missing = |at: Span| {
        at.error(
            "E_ARITY",
            "expected a fraction operand",
            "supply a numerator and denominator",
        )
    };
    let (numerator, left_group) = groupable(source, left, &span, depth, missing)?;
    let (denominator, right_group) = groupable(source, right, &span, depth, missing)?;
    Ok(Math::Fraction(Box::new(Fraction {
        notation: canonical.then_some(FractionNotation::Slash {
            left: left_group,
            right: right_group,
        }),
        span,
        numerator,
        denominator,
    })))
}

/// Peel only the parentheses consumed by Typst as structural grouping
/// on a slash or script. The caller owns the missing-argument diagnostic.
fn groupable(
    source: &Span,
    nodes: &[Node<'_>],
    owner: &Span,
    depth: usize,
    missing: impl Fn(Span) -> Diagnostic,
) -> Result<(Math, bool), Diagnostic> {
    if nodes.is_empty() {
        return Err(missing(owner.clone()));
    }
    if let [node] = nodes {
        if node.is_empty() {
            return Err(missing(source.at(node.offset())));
        }
        if node.kind() == Syntax::Math && !implicit_call(node) {
            let children: Vec<_> = node.children().collect();
            let [open, body, close] = children.as_slice() else {
                return Err(locate(source, node).unsupported());
            };
            if open.kind() != Syntax::LeftParen
                || body.kind() != Syntax::Math
                || close.kind() != Syntax::RightParen
            {
                return Err(locate(source, node).unsupported());
            }
            if body.is_empty() {
                return Err(missing(locate(source, close)));
            }
            return Ok((
                sequence(source, &body.children().collect::<Vec<_>>(), depth)?,
                true,
            ));
        }
    }
    Ok((sequence(source, nodes, depth)?, false))
}
