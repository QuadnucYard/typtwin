//! Preserve literal text and decode whole-line comment markers.

use typtwin_model::{BlockDepth, Diagnostic, Item, Kind, Markup, Span};

use crate::syntax::{Element, Syntax, locate};

/// Only concrete literal tokens may enter the copied text run.
pub(super) fn read(
    source: &Span,
    node: &Element,
    body: &mut Markup,
    top: bool,
) -> Result<(), Diagnostic> {
    let span = locate(source, node);
    match node.kind() {
        Syntax::TokenComment if top && span.starts_line() => {
            // Only remove an escape marker when it protects one of the
            // two reserved payload prefixes.
            let width = match span.text().as_bytes() {
                [b'%', b'!', b'!' | b'|', ..] => 2,
                [b'%', b'!', ..] => return Err(span.unsupported()),
                _ => 1,
            };
            let range = span.range();
            let payload = span.slice(range.start + width..range.end).expect("comment");
            body.0.push(Item {
                span,
                kind: Kind::Comment(payload),
            });
        }
        Syntax::TokenWord
        | Syntax::TokenWhiteSpace
        | Syntax::TokenLineBreak
        | Syntax::TokenComma
        | Syntax::TokenSemicolon
        | Syntax::TokenLParen
        | Syntax::TokenRParen
        | Syntax::TokenLBracket
        | Syntax::TokenRBracket
        | Syntax::TokenSlash
        | Syntax::TokenApostrophe
        | Syntax::TokenDitto
        | Syntax::TokenAtSign
        | Syntax::TokenAsterisk => body.text(span),
        _ => return Err(span.unsupported()),
    }
    Ok(())
}

/// Decode only a complete block. A marker without a balanced payload or
/// a live suffix would otherwise turn a LaTeX comment into active Typst.
pub(super) fn block(
    source: &Span,
    first: Span,
    nodes: &mut &[Element],
    body: &mut Markup,
) -> Result<(), Diagnostic> {
    if !first.prefix().is_empty() && !first.prefix().ends_with(['\r', '\n']) {
        return Err(first.unsupported());
    }
    if !first.text()[2..]
        .trim_start_matches([' ', '\t'])
        .starts_with("/*")
    {
        return Err(first.unsupported());
    }
    let mut depth = BlockDepth::default();
    let mut lines = Vec::new();
    let mut line = first.clone();
    loop {
        let start = line.range().start + 2;
        if let Some(width) = depth.scan(&line.text()[2..]) {
            let end = start + width;
            let suffix = line.slice(end..line.range().end).expect("block suffix");
            if !suffix.text().trim_matches([' ', '\t']).is_empty() {
                return Err(suffix.unsupported());
            }
            let last = line.slice(start..end).expect("closing line");
            let span = first.through(&last);
            lines.push(last);
            body.0.push(Item {
                span,
                kind: Kind::Block(lines),
            });
            if !suffix.text().is_empty() {
                body.text(suffix);
            }
            return Ok(());
        }
        let [ending, next, rest @ ..] = *nodes else {
            return Err(line.unsupported());
        };
        let gap = locate(source, ending);
        let following = locate(source, next);
        // MiTeX groups repeated newlines. An empty interior line must
        // carry its own marker, so only one terminator can separate rows.
        if ending.kind() != Syntax::TokenLineBreak
            || !matches!(gap.text(), "\r" | "\n" | "\r\n")
            || next.kind() != Syntax::TokenComment
            || !following.text().starts_with("%|")
        {
            return Err(line.unsupported());
        }
        lines.push(source.slice(start..gap.range().end).expect("marked line"));
        line = following;
        *nodes = rest;
    }
}
