//! Interpret concrete formula siblings without expanding TeX commands.

mod arguments;
mod delimiters;
mod write;

use arguments::{call, scripts};
use delimiters::parenthesized;
use typtwin_model::{
    Diagnostic, Kind, Language, MAX_MATH_DEPTH, Math, Span, Symbol, TranslationOptions,
    math_punctuation,
};
pub(super) use write::emit;

use crate::syntax::{Element, Syntax, argument, locate, tokens};

/// Match the concrete delimiter pair. MiTeX uses the same token kinds
/// for several spellings, including unsupported double dollars.
pub(super) fn equation(
    source: &Span,
    node: &Element,
    top: bool,
    options: TranslationOptions,
) -> Result<Kind, Diagnostic> {
    let children: Vec<_> = node
        .as_node()
        .expect("formula node")
        .children_with_tokens()
        .collect();
    let Some((open, rest)) = children.split_first() else {
        return Err(locate(source, node).unsupported());
    };
    let (display, end, spelling) = match (open.kind(), locate(source, open).text()) {
        (Syntax::TokenDollar, "$") => (false, Syntax::TokenDollar, "$"),
        (Syntax::TokenBeginMath, r"\(") => (false, Syntax::TokenEndMath, r"\)"),
        (Syntax::TokenBeginMath, r"\[") if top => (true, Syntax::TokenEndMath, r"\]"),
        _ => return Err(locate(source, open).unsupported()),
    };
    // Read the arguments first so an incomplete fraction still identifies
    // its missing group even if the closing delimiter is missing too.
    let closed = rest
        .last()
        .is_some_and(|n| n.kind() == end && locate(source, n).text() == spelling);
    let contents = if closed {
        &rest[..rest.len() - 1]
    } else {
        rest
    };
    let start = locate(source, open).range().end;
    let end = contents
        .last()
        .map_or(start, |last| locate(source, last).range().end);
    let inner = source.slice(start..end).expect("formula interior");
    let body = if display && inner.text().starts_with(r"\begin{aligned}") {
        let flat = tokens(contents);
        let [_, name, body @ .., end, last] = flat.as_slice() else {
            return Err(inner.unsupported());
        };
        if locate(source, name).text() != "{aligned}"
            || locate(source, end).text() != r"\end"
            || locate(source, last).text() != "{aligned}"
        {
            return Err(inner.unsupported());
        }
        Math::grid(inner, false, read_parts(source, body, 0, options, true)?)?
    } else {
        sequence(source, contents, start, 0, options)?
    };
    if !closed {
        return Err(source.at(locate(source, node).range().end).unsupported());
    }
    Ok(Kind::Equation { display, body })
}

/// Each command consumes its own groups. A punctuation symbol never
/// owns a sibling and never requires an operand on either side.
pub(super) fn sequence(
    source: &Span,
    contents: &[Element],
    offset: usize,
    depth: usize,
    options: TranslationOptions,
) -> Result<Math, Diagnostic> {
    let nodes = tokens(contents);
    let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
        return Err(source.at(offset).unsupported());
    };
    let span = locate(source, first).through(&locate(source, last));
    Math::sequence(span, read_parts(source, &nodes, depth, options, false)?)
}

/// Read neighboring terms without crossing an argument boundary.
fn read_parts(
    source: &Span,
    mut nodes: &[Element],
    depth: usize,
    options: TranslationOptions,
    grid: bool,
) -> Result<Vec<Math>, Diagnostic> {
    let mut parts = Vec::new();
    while let Some((node, rest)) = nodes.split_first() {
        nodes = rest;
        let span = locate(source, node);
        match node.kind() {
            Syntax::TokenWhiteSpace if span.text().bytes().all(|b| matches!(b, b' ' | b'\t')) => {
                parts.push(Math::Literal(span))
            }
            Syntax::TokenLineBreak | Syntax::TokenAmpersand if grid => {
                parts.push(Math::Literal(span))
            }
            Syntax::ItemNewLine if grid && span.text() == r"\\" => parts.push(Math::Break(span)),
            Syntax::ItemCmd if span.text() == r"\begin" && depth < MAX_MATH_DEPTH => {
                let (name, _) = argument(source, &mut nodes, span.range().end)?;
                if name.text() != "{cases}" {
                    return Err(name.unsupported());
                }
                // An inner environment cannot terminate the outer cases.
                let mut nested = 0;
                let end = nodes
                    .iter()
                    .position(|n| {
                        match locate(source, n).text() {
                            r"\begin" => nested += 1,
                            r"\end" if nested == 0 => return true,
                            r"\end" => nested -= 1,
                            _ => {}
                        }
                        false
                    })
                    .ok_or_else(|| span.unsupported())?;
                let rows = read_parts(source, &nodes[..end], depth + 1, options, true)?;
                let close = locate(source, &nodes[end]);
                nodes = &nodes[end + 1..];
                let (last, _) = argument(source, &mut nodes, close.range().end)?;
                if last.text() != name.text() {
                    return Err(last.unsupported());
                }
                parts.push(Math::grid(span.through(&last), true, rows)?);
            }
            Syntax::TokenComma
            | Syntax::TokenSemicolon
            | Syntax::TokenAsterisk
            | Syntax::TokenSlash => parts.push(Math::Literal(span)),
            Syntax::ItemCmd if span.text() == r"\%" => {
                parts.push(Math::Literal(span.at(span.range().start + 1)))
            }
            Syntax::TokenApostrophe => {
                let base = parts
                    .pop()
                    .filter(Math::can_attach)
                    .ok_or_else(|| span.unsupported())?;
                parts.push(Math::Prime {
                    span: base.span().through(&span),
                    base: Box::new(base),
                });
            }
            Syntax::TokenWord => word(span, &mut parts)?,
            Syntax::TokenLParen | Syntax::TokenLBracket | Syntax::ItemCmd
                if matches!(span.text(), "(" | "[" | r"\{") && depth < MAX_MATH_DEPTH =>
            {
                // Only adjacent letters and bare named symbols absorb
                // parentheses. A scripted symbol or number stays separate.
                let head = match parts.last() {
                    Some(Math::Quoted {
                        operator: false, ..
                    }) => parts.pop().map(Box::new),
                    Some(Math::Symbol { .. } | Math::Use { .. }) if span.text() == "(" => {
                        parts.pop().map(Box::new)
                    }
                    Some(Math::Literal(letter))
                        if letter.text().starts_with(|c: char| c.is_ascii_alphabetic()) =>
                    {
                        parts.pop().map(Box::new)
                    }
                    _ => None,
                };
                parts.push(parenthesized(
                    source,
                    &span,
                    head,
                    &mut nodes,
                    depth + 1,
                    options,
                )?);
            }
            Syntax::ItemLR if !options.latex_compat && depth < MAX_MATH_DEPTH => {
                parts.push(delimiters::delimited(source, node, depth + 1, options)?)
            }
            Syntax::ItemCmd => {
                let term = if let Some(symbol) = span
                    .text()
                    .strip_prefix('\\')
                    .and_then(|name| Symbol::named(Language::Latex, name))
                {
                    Math::Symbol { span, symbol }
                } else {
                    call(source, node, &mut nodes, depth, options)?
                };
                // Only bare control words need a terminator. Do not consume
                // empty arguments belonging to other kinds of command.
                if matches!(term, Math::Symbol { .. } | Math::Use { .. })
                    && let [group, next, ..] = nodes
                    && group.kind() == Syntax::ItemCurly
                    && locate(source, group).text() == "{}"
                    && locate(source, next)
                        .text()
                        .starts_with(|c: char| c.is_ascii_alphabetic())
                {
                    nodes = &nodes[1..];
                }
                parts.push(term);
            }
            _ => return Err(span.unsupported()),
        }
        // MiTeX can attach a script to a whole compact token. First
        // split the token, then attach only to its last complete term.
        if nodes
            .first()
            .is_some_and(|n| matches!(n.kind(), Syntax::TokenCaret | Syntax::TokenUnderscore))
        {
            let base = parts.pop().expect("one or more math items");
            parts.push(scripts(source, base, &mut nodes, depth, options)?);
        }
    }
    Ok(parts)
}

/// TeX can group many neighboring atoms into one token. Scan digit
/// runs and their optional decimal tail before splitting punctuation.
fn word(word: Span, parts: &mut Vec<Math>) -> Result<(), Diagnostic> {
    let bytes = word.text().as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        let first = bytes[i];
        if first.is_ascii_digit() {
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
        } else if first.is_ascii_alphabetic() || math_punctuation(first) {
            i += 1;
        } else {
            return Err(word.at(word.range().start + i).unsupported());
        }
        let offset = word.range().start;
        parts.push(Math::Literal(
            word.slice(offset + start..offset + i).expect("ASCII term"),
        ));
    }
    Ok(())
}
