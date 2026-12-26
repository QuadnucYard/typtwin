//! Read declarations from concrete tokens without evaluating code.

use typtwin_model::{Diagnostic, Kind, Name, Span, UnsupportedPolicy, Value, is_integer};

use crate::{
    math,
    syntax::{Node, Syntax, locate},
};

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
            value: Value::Content(super::read(source, policy, contents, false, 0)?),
        });
    }
    // Check the delimiters before using their widths as UTF-8 offsets.
    let Some(inner) = body
        .text()
        .strip_prefix('$')
        .and_then(|s| s.strip_suffix('$'))
    else {
        return Err(body.unsupported());
    };
    if value.kind() != Syntax::Equation {
        return Err(body.unsupported());
    }
    if !is_integer(inner) {
        let Kind::Equation {
            display: false,
            body: formula,
        } = math::equation(source, value, false)?
        else {
            return Err(body.unsupported());
        };
        return Ok(Kind::Define {
            name,
            value: Value::Formula(Box::new(formula)),
        });
    }
    Ok(Kind::Define {
        name,
        value: Value::Integer(
            source
                .slice(value.offset() + 1..body.range().end - 1)
                .expect("integer between dollars"),
        ),
    })
}
