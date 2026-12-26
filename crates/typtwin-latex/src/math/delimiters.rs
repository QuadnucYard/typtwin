//! Distinguish visible fences from paired delimiters representing unary calls.

use typtwin_model::{Diagnostic, Fence, Language, Math, Span, TranslationOptions, Unary};

use super::sequence;
use crate::syntax::{Element, Syntax, locate};

/// Find the closing delimiter within this argument. Braced command
/// arguments remain opaque so an inner delimiter cannot close this pair.
pub(super) fn parenthesized(
    source: &Span,
    open: &Span,
    head: Option<Box<Math>>,
    nodes: &mut &[Element],
    depth: usize,
    options: TranslationOptions,
) -> Result<Math, Diagnostic> {
    let fence = match open.text() {
        "(" => Fence::Round,
        "[" => Fence::Square,
        _ => Fence::Set,
    };
    let (left, right) = fence.pair(Language::Latex);
    let mut nested = 0;
    for (i, token) in nodes.iter().enumerate() {
        match locate(source, token).text() {
            t if t == left => nested += 1,
            t if t == right && nested == 0 => {
                let (contents, padded) = match &nodes[..i] {
                    [a, inner @ .., b]
                        if locate(source, a).text() == " " && locate(source, b).text() == " " =>
                    {
                        (inner, true)
                    }
                    inner => (inner, false),
                };
                let body = sequence(source, contents, open.range().end, depth, options)?;
                let span = head
                    .as_deref()
                    .map_or(open, Math::span)
                    .through(&locate(source, token));
                *nodes = &nodes[i + 1..];
                return Ok(Math::Delimited {
                    span,
                    fence,
                    padded,
                    head,
                    body: Box::new(body),
                });
            }
            t if t == right => nested -= 1,
            _ => {}
        }
    }
    Err(open.unsupported())
}

/// Each complete pair identifies one specific function. In particular,
/// round shares one delimiter with floor and the other with ceiling.
pub(super) fn unary_pair(function: Unary) -> Option<(&'static str, &'static str)> {
    match function {
        Unary::Abs => Some((r"\left|", r"\right|")),
        Unary::Norm => Some((r"\left\|", r"\right\|")),
        Unary::Floor => Some((r"\left\lfloor", r"\right\rfloor")),
        Unary::Ceil => Some((r"\left\lceil", r"\right\rceil")),
        Unary::Round => Some((r"\left\lfloor", r"\right\rceil")),
        Unary::Cal | Unary::Blackboard | Unary::Hat | Unary::Tilde | Unary::Sqrt => None,
    }
}

/// Consume only paired, nonempty bodies. A control word delimiter needs
/// a separator exactly when the next token starts with a letter.
pub(super) fn delimited(
    source: &Span,
    node: &Element,
    depth: usize,
    options: TranslationOptions,
) -> Result<Math, Diagnostic> {
    let span = locate(source, node);
    let children: Vec<_> = node
        .as_node()
        .expect("paired delimiters")
        .children_with_tokens()
        .collect();
    let [left, body @ .., right] = children.as_slice() else {
        return Err(span.unsupported());
    };
    if left.kind() != Syntax::ClauseLR || right.kind() != Syntax::ClauseLR {
        return Err(span.unsupported());
    }
    let open = locate(source, left);
    let close = locate(source, right);
    let function = Unary::ALL
        .into_iter()
        .find(|&f| unary_pair(f) == Some((open.text(), close.text())))
        .ok_or_else(|| span.unsupported())?;
    let body = match body {
        [space, next, ..]
            if open.text().ends_with(|c: char| c.is_ascii_alphabetic())
                && locate(source, space).text() == " "
                && locate(source, next)
                    .text()
                    .starts_with(|c: char| c.is_ascii_alphabetic()) =>
        {
            &body[1..]
        }
        _ => body,
    };
    if body.is_empty() {
        return Err(close.error(
            "E_ARITY",
            "expected one math argument",
            "supply one complete argument",
        ));
    }
    Ok(Math::Unary {
        span,
        function,
        argument: Box::new(sequence(source, body, open.range().end, depth, options)?),
    })
}
