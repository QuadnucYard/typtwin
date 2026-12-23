//! Read math lists from concrete Typst nodes without evaluating expressions.

mod write;

use typst_syntax::ast::Equation;
use typtwin_model::{Diagnostic, Kind, Language, Math, Span, Symbol, is_math_literal};
pub(super) use write::emit;

use crate::syntax::{Node, Syntax, locate};

/// Read the complete dollar pair and retain the equation placement.
pub(super) fn equation(source: &Span, node: &Node<'_>, top: bool) -> Result<Kind, Diagnostic> {
    let unsupported = || locate(source, node).unsupported();
    let equation = node.get().cast::<Equation>().ok_or_else(unsupported)?;
    let children: Vec<_> = node.children().collect();
    let (open, body, close, display) = match children.as_slice() {
        [open, body, close] if !equation.block() => (open, body, close, false),
        [open, left, body, right, close]
            if top
                && equation.block()
                && locate(source, left).text() == " "
                && locate(source, right).text() == " " =>
        {
            (open, body, close, true)
        }
        _ => return Err(unsupported()),
    };
    if open.kind() != Syntax::Dollar
        || body.kind() != Syntax::Math
        || body.is_empty()
        || close.kind() != Syntax::Dollar
    {
        return Err(unsupported());
    }
    Ok(Kind::Equation {
        display,
        body: sequence(source, &body.children().collect::<Vec<_>>(), 0)?,
    })
}

/// A symbol can occur anywhere in a math list. Only structural nodes
/// consume arguments.
fn sequence(source: &Span, nodes: &[Node<'_>], depth: usize) -> Result<Math, Diagnostic> {
    let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
        return Err(source.unsupported());
    };
    let span = locate(source, first).through(&locate(source, last));
    Math::sequence(span, parts(source, nodes, depth)?)
}

/// Preserve sibling order and the boundaries of nested arguments.
fn parts(source: &Span, nodes: &[Node<'_>], _depth: usize) -> Result<Vec<Math>, Diagnostic> {
    let mut parts = Vec::new();
    for node in nodes {
        let span = locate(source, node);
        let part = match node.kind() {
            Syntax::Escape if span.text() == r"\/" => {
                Math::Literal(span.at(span.range().start + 1))
            }
            Syntax::MathText | Syntax::Comma
                if is_math_literal(span.text())
                    || matches!(
                        span.text(),
                        "+" | "=" | "," | "." | ":" | "?" | "|" | "<" | ">" | "%"
                    ) =>
            {
                Math::Literal(span)
            }
            Syntax::MathShorthand if span.text() == "-" => Math::Literal(span),
            Syntax::MathIdent | Syntax::MathFieldAccess | Syntax::MathShorthand => {
                let symbol = Symbol::named(Language::Typst, span.text())
                    .ok_or_else(|| span.unsupported())?;
                Math::Symbol { span, symbol }
            }

            Syntax::Space if span.text().bytes().all(|b| matches!(b, b' ' | b'\t')) => {
                Math::Literal(span)
            }
            _ => return Err(span.unsupported()),
        };
        parts.push(part);
    }
    Ok(parts)
}
