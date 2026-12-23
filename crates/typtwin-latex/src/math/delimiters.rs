//! Distinguish visible fences from paired delimiters representing unary calls.

use typtwin_model::{Diagnostic, Fence, Language, Math, Span};

use super::sequence;
use crate::syntax::{Element, locate};

/// Find the closing delimiter within this argument. Braced command
/// arguments remain opaque so an inner delimiter cannot close this pair.
pub(super) fn parenthesized(
    source: &Span,
    open: &Span,
    head: Option<Box<Math>>,
    nodes: &mut &[Element],
    depth: usize,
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
                let body = sequence(source, contents, open.range().end, depth)?;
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
