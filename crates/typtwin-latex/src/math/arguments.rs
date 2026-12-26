//! Read complete braced math arguments at their own depth.

use typtwin_model::{Diagnostic, Fraction, MAX_MATH_DEPTH, Math, Rules, Script, Span, Unary};

use super::sequence;
use crate::syntax::{Element, Syntax, argument, command, locate};

/// Check arity locally so a missing operand cannot consume a sibling.
pub(super) fn call(
    source: &Span,
    call: &Element,
    nodes: &mut &[Element],
    depth: usize,
    rules: Rules<'_>,
) -> Result<Math, Diagnostic> {
    let name = locate(source, call);
    if matches!(name.text(), r"\operatorname" | r"\text") {
        let (group, _) = argument(source, nodes, name.range().end)?;
        return Math::quoted(name.through(&group), group, name.text() == r"\operatorname");
    }
    let unary = Unary::ALL
        .into_iter()
        .filter(|&f| rules.options.latex_compat || super::delimiters::unary_pair(f).is_none())
        .find(|f| name.text().strip_prefix('\\') == Some(f.latex()));
    let template = name
        .text()
        .strip_prefix('\\')
        .and_then(|word| rules.functions.iter().find(|f| f.latex == word));
    if name.text() != r"\frac" && unary.is_none() && template.is_none() {
        return Ok(Math::Use {
            name: command(source, call)?,
            group: None,
        });
    }
    if depth == MAX_MATH_DEPTH {
        return Err(name.unsupported());
    }
    if let Some(function) = template {
        let mut arguments = Vec::with_capacity(function.arity);
        let mut span = name;
        for _ in 0..function.arity {
            let (group, argument) = operand(source, nodes, span.range().end, depth + 1, rules)?;
            span = span.through(&group);
            arguments.push(argument);
        }
        return Ok(Math::Call {
            span,
            function: function.clone(),
            arguments,
        });
    }
    let (group, first) = operand(source, nodes, name.range().end, depth + 1, rules)?;
    if let Some(function) = unary {
        return Ok(Math::Unary {
            function,
            span: name.through(&group),
            argument: Box::new(first),
        });
    }
    let (last, denominator) = operand(source, nodes, group.range().end, depth + 1, rules)?;
    Ok(Math::Fraction(Box::new(Fraction {
        notation: None,
        span: name.through(&last),
        numerator: first,
        denominator,
    })))
}

/// Parse each complete script group with the same grammar as other
/// math arguments. A repeated marker cannot attach twice to one base.
pub(super) fn scripts(
    source: &Span,
    base: Math,
    nodes: &mut &[Element],
    depth: usize,
    rules: Rules<'_>,
) -> Result<Math, Diagnostic> {
    if !base.can_attach() || depth == MAX_MATH_DEPTH {
        return Err(base.span().unsupported());
    }
    let mut scripts = Vec::<Script>::new();
    let mut span = base.span().clone();
    while let Some((marker, rest)) = nodes.split_first() {
        if !matches!(marker.kind(), Syntax::TokenCaret | Syntax::TokenUnderscore) {
            break;
        }
        let marker = locate(source, marker);
        if scripts.iter().any(|s| s.marker.text() == marker.text()) {
            return Err(marker.unsupported());
        }
        *nodes = rest;
        let (group, value) = operand(source, nodes, marker.range().end, depth + 1, rules)?;
        scripts.push(Script {
            marker,
            value,
            group: None,
        });
        span = base.span().through(&group);
    }
    Ok(Math::Scripts {
        span,
        base: Box::new(base),
        scripts,
    })
}

/// A nested command may consume groups only inside its own operand.
fn operand(
    source: &Span,
    nodes: &mut &[Element],
    offset: usize,
    depth: usize,
    rules: Rules<'_>,
) -> Result<(Span, Math), Diagnostic> {
    let (group, children) = argument(source, nodes, offset)?;
    let value = sequence(source, &children, offset + 1, depth, rules)?;
    Ok((group, value))
}
