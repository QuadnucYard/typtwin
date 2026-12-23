//! Read named calls and keep each argument within its own delimiters.

use typtwin_model::{Diagnostic, Fence, Language, Math, Span, Symbol};

use super::{implicit_call, sequence};
use crate::syntax::{Node, Syntax, locate};

/// Match an entire name before consuming call arguments.
pub(super) fn call(source: &Span, call: &Node<'_>, depth: usize) -> Result<Math, Diagnostic> {
    let span = locate(source, call);
    let children: Vec<_> = call.children().collect();
    let [name, args] = children.as_slice() else {
        return Err(span.unsupported());
    };
    if name.kind() != Syntax::MathIdent || args.kind() != Syntax::MathArgs {
        return Err(locate(source, name).unsupported());
    }
    let function = locate(source, name);
    let tokens: Vec<_> = args.children().collect();
    let unsupported = || locate(source, args).unsupported();
    let [open, inner @ .., close] = tokens.as_slice() else {
        return Err(unsupported());
    };
    if open.kind() != Syntax::LeftParen || close.kind() != Syntax::RightParen {
        return Err(unsupported());
    }
    if let Some(symbol) = Symbol::named(Language::Typst, function.text()) {
        if inner.is_empty() || inner.iter().any(|t| t.is_empty()) {
            return Err(unsupported());
        }
        return Ok(Math::Delimited {
            span,
            fence: Fence::Round,
            padded: false,
            head: Some(Box::new(Math::Symbol {
                span: function,
                symbol,
            })),
            body: Box::new(operand(source, inner, depth)?),
        });
    }
    Err(function.unsupported())
}

/// Typst wraps multiple siblings in an argument in a Math node.
/// Only peel this wrapper, keeping nested calls and scripts intact.
fn operand(source: &Span, nodes: &[Node<'_>], depth: usize) -> Result<Math, Diagnostic> {
    match nodes {
        [node] if node.kind() == Syntax::Math && !implicit_call(node) => {
            sequence(source, &node.children().collect::<Vec<_>>(), depth)
        }
        _ => sequence(source, nodes, depth),
    }
}
