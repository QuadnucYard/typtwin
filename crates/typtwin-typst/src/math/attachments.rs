//! Handle the structural grouping shared by slash fractions and scripts.

use typtwin_model::{Diagnostic, Fraction, FractionNotation, Math, MathFunction, Script, Span};

use super::{implicit_call, sequence};
use crate::syntax::{Node, Syntax, locate};

/// Respect Typst's grouping and precedence. Nested slashes live in
/// their own MathFrac nodes, so only a direct slash can split this pair.
pub(super) fn slash(
    source: &Span,
    functions: &[MathFunction],
    node: &Node<'_>,
    depth: usize,
) -> Result<Math, Diagnostic> {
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
    let (numerator, left_group) = groupable(source, functions, left, &span, depth, missing)?;
    let (denominator, right_group) = groupable(source, functions, right, &span, depth, missing)?;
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
    functions: &[MathFunction],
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
                sequence(
                    source,
                    functions,
                    &body.children().collect::<Vec<_>>(),
                    depth,
                )?,
                true,
            ));
        }
    }
    Ok((sequence(source, functions, nodes, depth)?, false))
}

/// Read one complete argument per marker. A hash and its identifier
/// are two concrete nodes but together form a single math term.
pub(super) fn scripts(
    source: &Span,
    functions: &[MathFunction],
    node: &Node<'_>,
    depth: usize,
) -> Result<Math, Diagnostic> {
    let span = locate(source, node);
    let children: Vec<_> = node.children().collect();
    if let [term, prime] = children.as_slice()
        && prime.kind() == Syntax::MathPrimes
        && locate(source, prime).text() == "'"
    {
        let base = sequence(source, functions, std::slice::from_ref(term), depth)?;
        if !base.can_attach() {
            return Err(span.unsupported());
        }
        return Ok(Math::Prime {
            span,
            base: Box::new(base),
        });
    }
    let Some(split) = children
        .iter()
        .position(|n| matches!(n.kind(), Syntax::Hat | Syntax::Underscore))
    else {
        return Err(span.unsupported());
    };
    let (nodes, mut rest) = children.split_at(split);
    if nodes.is_empty() {
        return Err(span.unsupported());
    }
    let base = sequence(source, functions, nodes, depth)?;
    if !base.can_attach() {
        return Err(base.span().unsupported());
    }
    let mut scripts = Vec::<Script>::new();
    while let Some((marker, tail)) = rest.split_first() {
        let at = locate(source, marker);
        if !matches!(marker.kind(), Syntax::Hat | Syntax::Underscore)
            || scripts.iter().any(|s| s.marker.text() == at.text())
        {
            return Err(at.unsupported());
        }
        let missing = |at: Span| {
            at.error(
                "E_ARITY",
                "expected a script argument",
                "supply one subscript or superscript",
            )
        };
        let Some(first) = tail.first() else {
            return Err(missing(source.at(at.range().end)));
        };
        // Keep repeated ungrouped markers outside the supported syntax.
        // Parentheses can explicitly place an attachment inside a script.
        if first.kind() == Syntax::MathAttach {
            return Err(locate(source, first).unsupported());
        }
        let count = if first.kind() == Syntax::Hash { 2 } else { 1 };
        let Some((nodes, remaining)) = tail.split_at_checked(count) else {
            return Err(missing(locate(source, first)));
        };
        let (value, grouped) = groupable(source, functions, nodes, &span, depth, missing)?;
        scripts.push(Script {
            marker: at,
            value,
            group: grouped.then(|| locate(source, first)),
        });
        rest = remaining;
    }
    Ok(Math::Scripts {
        span,
        base: Box::new(base),
        scripts,
    })
}
