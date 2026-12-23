//! Preserve literal text and decode whole-line comment markers.

use typtwin_model::{Diagnostic, Item, Kind, Markup, Span};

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
                [b'%', b'!' | b'|', ..] => return Err(span.unsupported()),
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
