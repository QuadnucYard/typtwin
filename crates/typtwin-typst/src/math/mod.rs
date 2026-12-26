//! Read math lists from concrete Typst nodes without evaluating expressions.

mod attachments;
mod calls;
pub(super) mod notation;
mod write;

use attachments::{scripts, slash};
use calls::call;
use typst_syntax::ast::Equation;
use typtwin_model::{
    Diagnostic, Fence, Kind, Language, MAX_MATH_DEPTH, Math, MathFunction, Name, Span, Symbol,
    is_math_literal, math_punctuation,
};
pub(super) use write::emit;

use crate::syntax::{Node, Syntax, locate};

/// Read the complete dollar pair and retain the equation placement.
pub(super) fn equation(
    source: &Span,
    functions: &[MathFunction],
    node: &Node<'_>,
    top: bool,
) -> Result<Kind, Diagnostic> {
    let unsupported = || locate(source, node).unsupported();
    let equation = node.get().cast::<Equation>().ok_or_else(unsupported)?;
    let children: Vec<_> = node.children().collect();
    if let [open, left, body, right, close] = children.as_slice()
        && top
        && equation.block()
        && open.kind() == Syntax::Dollar
        && close.kind() == Syntax::Dollar
        && body.kind() == Syntax::Math
        && locate(source, left).text().contains(['\r', '\n'])
        && locate(source, right).text().contains(['\r', '\n'])
    {
        let mut tokens = vec![left.clone()];
        tokens.extend(body.children());
        tokens.push(right.clone());
        let rows = parts(source, functions, &tokens, 0, Some(Syntax::Linebreak))?;
        return Ok(Kind::Equation {
            display: true,
            body: Math::grid(locate(source, node), false, rows)?,
        });
    }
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
        body: sequence(source, functions, &body.children().collect::<Vec<_>>(), 0)?,
    })
}

/// A symbol can occur anywhere in a math list. Only structural nodes
/// consume arguments.
fn sequence(
    source: &Span,
    functions: &[MathFunction],
    nodes: &[Node<'_>],
    depth: usize,
) -> Result<Math, Diagnostic> {
    let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
        return Err(source.unsupported());
    };
    let span = locate(source, first).through(&locate(source, last));
    Math::sequence(span, parts(source, functions, nodes, depth, None)?)
}

/// Preserve sibling order and the boundaries of nested arguments.
fn parts(
    source: &Span,
    functions: &[MathFunction],
    nodes: &[Node<'_>],
    depth: usize,
    row_break: Option<Syntax>,
) -> Result<Vec<Math>, Diagnostic> {
    let mut terms = Vec::new();
    let mut siblings = nodes.iter();
    while let Some(node) = siblings.next() {
        let span = locate(source, node);
        let part = match node.kind() {
            Syntax::Str if span.text().ends_with('"') => Math::quoted(span.clone(), span, false)?,
            Syntax::Space | Syntax::MathAlignPoint if row_break.is_some() => Math::Literal(span),
            kind if Some(kind) == row_break => Math::Break(span),
            Syntax::Hash => {
                let Some(name) = siblings.next() else {
                    return Err(span.unsupported());
                };
                reference(source, name)?
            }
            Syntax::Escape if span.text() == r"\/" => {
                Math::Literal(span.at(span.range().start + 1))
            }
            // Typst splits punctuation across token kinds. A multi-byte
            // shorthand must reach the symbol table as one complete unit.
            Syntax::MathText
            | Syntax::MathShorthand
            | Syntax::Comma
            | Syntax::Semicolon
            | Syntax::Bang
            | Syntax::Dot
                if is_math_literal(span.text())
                    || span.text() == "%"
                    || matches!(span.text().as_bytes(), [byte] if math_punctuation(*byte)) =>
            {
                Math::Literal(span)
            }
            Syntax::MathIdent if Symbol::named(Language::Typst, span.text()).is_none() => {
                Math::Bare(Name::new(span))
            }
            Syntax::MathIdent | Syntax::MathFieldAccess | Syntax::MathShorthand => {
                let symbol = Symbol::named(Language::Typst, span.text())
                    .ok_or_else(|| span.unsupported())?;
                Math::Symbol { span, symbol }
            }

            Syntax::Space if span.text().bytes().all(|b| matches!(b, b' ' | b'\t')) => {
                Math::Literal(span)
            }
            Syntax::MathDelimited if depth < MAX_MATH_DEPTH => {
                parenthesized(source, functions, node, None, depth + 1)?
            }
            Syntax::Math if implicit_call(node) && depth < MAX_MATH_DEPTH => {
                let mut pair = node.children();
                let head = sequence(
                    source,
                    functions,
                    &[pair.next().expect("implicit head")],
                    depth + 1,
                )?;
                parenthesized(
                    source,
                    functions,
                    &pair.next().expect("implicit argument"),
                    Some(head),
                    depth + 1,
                )?
            }
            Syntax::Math if depth < MAX_MATH_DEPTH => {
                // Typst wraps some adjacent terms in a list without source
                // delimiters. TeX leaves those same terms as siblings.
                let children: Vec<_> = node.children().collect();
                if children.is_empty() {
                    return Err(span.unsupported());
                }
                terms.extend(parts(source, functions, &children, depth + 1, None)?);
                continue;
            }
            Syntax::MathAttach if depth < MAX_MATH_DEPTH => {
                scripts(source, functions, node, depth + 1)?
            }
            Syntax::MathFrac if depth < MAX_MATH_DEPTH => {
                slash(source, functions, node, depth + 1)?
            }
            Syntax::MathCall if depth < MAX_MATH_DEPTH => call(source, functions, node, depth + 1)?,
            _ => return Err(span.unsupported()),
        };
        terms.push(part);
    }
    Ok(terms)
}

/// The parser also uses Math for implicit calls such as f(b).
/// An argument list wrapper around 2(b) has the same child kinds as
/// f(b). A letter or quoted head is part of an implicit call.
fn implicit_call(node: &Node<'_>) -> bool {
    let mut children = node.children();
    children.len() == 2
        && children.next().is_some_and(|n| {
            n.kind() == Syntax::Str
                || n.kind() == Syntax::MathText
                    && matches!(n.get().leaf_text().as_bytes(), [b'a'..=b'z' | b'A'..=b'Z'])
        })
        && children
            .next()
            .is_some_and(|n| n.kind() == Syntax::MathDelimited)
}

/// Keep both visible fences, even inside a structural script group.
fn parenthesized(
    source: &Span,
    functions: &[MathFunction],
    node: &Node<'_>,
    head: Option<Math>,
    depth: usize,
) -> Result<Math, Diagnostic> {
    let span = locate(source, node);
    let children: Vec<_> = node.children().collect();
    let (open, body, close, padded) = match children.as_slice() {
        [open, body, close] => (open, body, close, false),
        [open, a, body, b, close]
            if locate(source, a).text() == " " && locate(source, b).text() == " " =>
        {
            (open, body, close, true)
        }
        _ => return Err(span.unsupported()),
    };
    let fence = match locate(source, open).text() {
        "(" => Fence::Round,
        "[" => Fence::Square,
        "{" => Fence::Set,
        _ => return Err(span.unsupported()),
    };
    if locate(source, close).text() != fence.pair(Language::Typst).1
        || body.kind() != Syntax::Math
        || body.is_empty()
    {
        return Err(span.unsupported());
    }
    let body = sequence(
        source,
        functions,
        &body.children().collect::<Vec<_>>(),
        depth,
    )?;
    Ok(Math::Delimited {
        fence,
        padded,
        span: head
            .as_ref()
            .map_or_else(|| span.clone(), |h| h.span().through(&span)),
        head: head.map(Box::new),
        body: Box::new(body),
    })
}

/// Accept exactly one bare identifier or one parenthesized identifier
/// in code mode. Never interpret expressions inside a code group.
fn reference(source: &Span, node: &Node<'_>) -> Result<Math, Diagnostic> {
    let span = locate(source, node);
    if node.kind() == Syntax::Ident {
        return Ok(Math::Use {
            name: Name::new(span),
            group: None,
        });
    }
    if node.kind() != Syntax::Parenthesized {
        return Err(span.unsupported());
    }
    let children: Vec<_> = node.children().collect();
    let [open, name, close] = children.as_slice() else {
        return Err(span.unsupported());
    };
    if open.kind() != Syntax::LeftParen
        || name.kind() != Syntax::Ident
        || close.kind() != Syntax::RightParen
    {
        return Err(span.unsupported());
    }
    Ok(Math::Use {
        name: Name::new(locate(source, name)),
        group: Some(span),
    })
}
