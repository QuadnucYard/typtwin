//! Preserve literal text and decode whole-line comment markers.

use typtwin_model::{Diagnostic, Markup, Span};

use crate::syntax::{Element, Syntax, locate};

/// Only concrete literal tokens may enter the copied text run.
pub(super) fn read(
    source: &Span,
    node: &Element,
    body: &mut Markup,
    _top: bool,
) -> Result<(), Diagnostic> {
    let span = locate(source, node);
    match node.kind() {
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
