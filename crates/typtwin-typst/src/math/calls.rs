//! Resolve the syntax and arity of built-in and registered math calls.

use typst_syntax::ast::MathCall;
use typtwin_model::{
    Diagnostic, Fence, Fraction, FractionNotation, Language, Math, MathFunction, Name, Span,
    Symbol, Unary,
};

use super::{implicit_call, parts, sequence};
use crate::syntax::{Node, Syntax, locate};

/// Match a built-in or registered signature before consuming arguments.
pub(super) fn call(
    source: &Span,
    functions: &[MathFunction],
    call: &Node<'_>,
    depth: usize,
) -> Result<Math, Diagnostic> {
    let span = locate(source, call);
    let Some(typed) = call.get().cast::<MathCall>() else {
        return Err(span.unsupported());
    };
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
    if function.text() == "cases" {
        if inner.is_empty() {
            return Err(unsupported());
        }
        // Only direct commas in the argument list separate branches.
        let mut tokens = vec![];
        for token in inner {
            if token.kind() == Syntax::Math && !implicit_call(token) {
                tokens.extend(token.children());
            } else {
                tokens.push(token.clone());
            }
        }
        let rows = parts(source, functions, &tokens, depth, Some(Syntax::Comma))?;
        return Math::grid(span, true, rows);
    }
    // A named symbol followed by visible parentheses is still a symbol.
    // Typst parses the pair as a call even without a function binding.
    let symbol = Symbol::named(Language::Typst, function.text());
    if symbol.is_some()
        || (!matches!(function.text(), "frac" | "op" | "cases")
            && Unary::named(function.text()).is_none()
            && !functions.iter().any(|f| f.typst == function.text()))
    {
        if inner.is_empty() || inner.iter().any(|t| t.is_empty()) {
            return Err(unsupported());
        }
        return Ok(Math::Delimited {
            span,
            fence: Fence::Round,
            padded: false,
            head: Some(Box::new(match symbol {
                Some(symbol) => Math::Symbol {
                    span: function,
                    symbol,
                },
                None => Math::Bare(Name::new(function)),
            })),
            body: Box::new(operand(source, functions, inner, depth)?),
        });
    }
    if function.text() == "op" {
        let [arg] = inner else {
            return Err(unsupported());
        };
        if arg.kind() != Syntax::Str {
            return Err(locate(source, arg).unsupported());
        }
        return Math::quoted(span, locate(source, arg), true);
    }
    let unary = Unary::named(function.text());
    let count = typed.args().arg_items().count();
    if functions.iter().any(|f| f.typst == function.text()) {
        return template_call(source, functions, function, inner, close, count, depth);
    }
    let (arity, message, help) = match function.text() {
        "sqrt" => (
            1,
            "expected one square root argument",
            "supply a single radicand",
        ),
        "frac" => (
            2,
            "expected two fraction arguments",
            "supply a numerator and denominator",
        ),
        _ if unary.is_some() => (
            1,
            "expected one math argument",
            "supply one complete argument",
        ),
        _ => return Err(function.unsupported()),
    };
    if count != arity || tokens.iter().any(|t| t.is_empty()) {
        let at = tokens
            .iter()
            .find(|t| t.is_empty())
            .or_else(|| tokens.last())
            .unwrap_or(args);
        return Err(source.at(at.offset()).error("E_ARITY", message, help));
    }
    if let Some(function) = unary {
        return Ok(Math::Unary {
            function,
            span,
            argument: Box::new(operand(source, functions, inner, depth)?),
        });
    }

    // Only a comma at this call's depth separates the operands.
    let Some(comma) = inner.iter().position(|t| t.kind() == Syntax::Comma) else {
        return Err(unsupported());
    };
    let (first, rest) = inner.split_at(comma);
    let [_, space, second @ ..] = rest else {
        return Err(unsupported());
    };
    if space.kind() != Syntax::Space
        || locate(source, space).text() != " "
        || first.is_empty()
        || second.is_empty()
    {
        return Err(unsupported());
    }
    Ok(Math::Fraction(Box::new(Fraction {
        notation: Some(FractionNotation::Call),
        span,
        numerator: operand(source, functions, first, depth)?,
        denominator: operand(source, functions, second, depth)?,
    })))
}

/// Resolve an overload by its typed arity. Check the concrete separators
/// too, as the parser can recover missing or trailing arguments.
fn template_call(
    source: &Span,
    functions: &[MathFunction],
    name: Span,
    inner: &[Node<'_>],
    close: &Node<'_>,
    count: usize,
    depth: usize,
) -> Result<Math, Diagnostic> {
    let end = locate(source, close);
    let missing = || {
        let at = inner.iter().find(|n| n.is_empty()).unwrap_or(close);
        source.at(at.offset()).error(
            "E_ARITY",
            "wrong number of template arguments",
            "use a registered math function signature",
        )
    };
    let function = functions
        .iter()
        .find(|f| f.typst == name.text() && f.arity == count)
        .ok_or_else(missing)?;
    let mut arguments = Vec::with_capacity(count);
    // Nested commas belong to a child call and cannot split this list.
    for (index, mut part) in inner.split(|n| n.kind() == Syntax::Comma).enumerate() {
        if index > 0 {
            let (gap, rest) = part.split_first().ok_or_else(missing)?;
            if gap.kind() != Syntax::Space || locate(source, gap).text() != " " {
                return Err(locate(source, gap).unsupported());
            }
            part = rest;
        }
        if part.is_empty() || part.iter().any(|n| n.is_empty()) || index >= count {
            return Err(missing());
        }
        arguments.push(operand(source, functions, part, depth)?);
    }
    if arguments.len() != count {
        return Err(missing());
    }
    Ok(Math::Call {
        span: name.through(&end),
        function: function.clone(),
        arguments,
    })
}

/// Typst wraps multiple siblings in an argument in a Math node.
/// Only peel this wrapper, keeping nested calls and scripts intact.
fn operand(
    source: &Span,
    functions: &[MathFunction],
    nodes: &[Node<'_>],
    depth: usize,
) -> Result<Math, Diagnostic> {
    match nodes {
        [node] if node.kind() == Syntax::Math && !implicit_call(node) => sequence(
            source,
            functions,
            &node.children().collect::<Vec<_>>(),
            depth,
        ),
        _ => sequence(source, functions, nodes, depth),
    }
}
