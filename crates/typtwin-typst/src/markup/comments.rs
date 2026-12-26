//! Preserve block comment indentation and physical line endings.

use typtwin_model::{BlockDepth, Diagnostic, Item, Kind, Markup, Span};

/// Take the indentation from the preceding gap so LaTeX can prefix every
/// physical line at column zero. Keep the final line ending outside.
pub(super) fn block(source: &Span, token: &Span, body: &mut Markup) -> Result<Item, Diagnostic> {
    // Typst can recover an unclosed block as an ordinary comment token.
    if BlockDepth::default().scan(token.text()) != Some(token.text().len()) {
        return Err(token.unsupported());
    }
    let start = token.prefix().rfind(['\r', '\n']).map_or(0, |at| at + 1);
    if start < token.range().start {
        let Some(Item {
            kind: Kind::Text,
            span: gap,
        }) = body.0.last_mut()
        else {
            return Err(token.unsupported());
        };
        if gap.range().start == start {
            body.0.pop();
        } else {
            *gap = gap
                .slice(gap.range().start..start)
                .ok_or_else(|| token.unsupported())?;
        }
    }
    let span = source
        .slice(start..token.range().end)
        .expect("indented block");
    let mut lines = Vec::new();
    let mut cursor = start;
    let mut rest = span.text();
    while let Some(index) = rest.find(['\r', '\n']) {
        let width = if rest[index..].starts_with("\r\n") {
            2
        } else {
            1
        };
        let end = cursor + index + width;
        lines.push(span.slice(cursor..end).expect("block line"));
        cursor = end;
        rest = &rest[index + width..];
    }
    lines.push(span.slice(cursor..span.range().end).expect("closing line"));
    Ok(Item {
        span,
        kind: Kind::Block(lines),
    })
}
