//! Read declarations from concrete tokens without evaluating code.

use typtwin_model::{Diagnostic, Kind, Name, Span, UnsupportedPolicy, Value};

use crate::syntax::{Node, Syntax, locate};

/// Accept only simple top-level bindings with a complete, known body.
pub(super) fn definition(
    source: &Span,
    policy: UnsupportedPolicy,
    node: &Node<'_>,
) -> Result<Kind, Diagnostic> {
    let children: Vec<_> = node.children().collect();
    let [keyword, a, ident, b, equals, c, value] = children.as_slice() else {
        return Err(locate(source, node).unsupported());
    };
    if keyword.kind() != Syntax::Let
        || ident.kind() != Syntax::Ident
        || equals.kind() != Syntax::Eq
        || [a, b, c]
            .iter()
            .any(|space| locate(source, space).text() != " ")
    {
        return Err(locate(source, node).unsupported());
    }
    let body = locate(source, value);
    let name = Name::new(locate(source, ident));
    if value.kind() == Syntax::ContentBlock {
        let children: Vec<_> = value.children().collect();
        let [open, contents, close] = children.as_slice() else {
            return Err(body.unsupported());
        };
        if open.kind() != Syntax::LeftBracket
            || close.kind() != Syntax::RightBracket
            || contents.kind() != Syntax::Markup
            || contents.is_empty()
        {
            return Err(body.unsupported());
        }
        return Ok(Kind::Define {
            name,
            value: Value::Content(super::read(source, policy, contents, false)?),
        });
    }
    Err(body.unsupported())
}
