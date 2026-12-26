//! Read declarations from concrete tokens without evaluating code.

use typtwin_model::{Diagnostic, Kind, Math, Name, Rules, Span, Value, is_integer};

use crate::{
    math,
    syntax::{Node, Syntax, locate},
};

/// Accept only simple top-level bindings with a complete, known body.
pub(super) fn definition(
    source: &Span,
    rules: Rules<'_>,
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
            value: Value::Content(super::read(source, rules, contents, false, 0)?),
        });
    }
    if value.kind() == Syntax::FuncCall {
        let parts: Vec<_> = value.children().collect();
        let [callee, args] = parts.as_slice() else {
            return Err(body.unsupported());
        };
        let function = rules
            .functions
            .iter()
            .find(|f| f.typst == locate(source, callee).text() && f.arity == 1)
            .ok_or_else(|| body.unsupported())?;
        let args: Vec<_> = args.children().collect();
        let [open, arg, close] = args.as_slice() else {
            return Err(body.unsupported());
        };
        if open.kind() != Syntax::LeftParen
            || close.kind() != Syntax::RightParen
            || arg.kind() != Syntax::Equation
        {
            return Err(body.unsupported());
        }
        let Kind::Equation { body: argument, .. } =
            math::equation(source, rules.functions, arg, false)?
        else {
            unreachable!()
        };
        return Ok(Kind::Define {
            name,
            value: Value::Applied(Box::new(Math::Call {
                function: function.clone(),
                arguments: vec![argument],
                span: body,
            })),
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
        } = math::equation(source, rules.functions, value, false)?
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
