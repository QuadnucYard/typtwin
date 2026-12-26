//! Read literal image calls without opening files.

use typtwin_model::{Diagnostic, Kind, Span};

use crate::syntax::{Node, Syntax, locate};

/// Permit only an inert string and an optional fixed percentage width.
pub(super) fn image(source: &Span, node: &Node<'_>) -> Result<Kind, Diagnostic> {
    let bad = || locate(source, node).unsupported();
    let args = node.children().nth(1).ok_or_else(bad)?;
    let children: Vec<_> = args.children().collect();
    let [open, file, options @ .., close] = children.as_slice() else {
        return Err(bad());
    };
    if open.kind() != Syntax::LeftParen
        || close.kind() != Syntax::RightParen
        || file.kind() != Syntax::Str
        || !node.get().errors_and_warnings().0.is_empty()
    {
        return Err(bad());
    }
    let width = match options {
        [] => None,
        [comma, gap, named]
            if comma.kind() == Syntax::Comma
                && locate(source, gap).text() == " "
                && named.kind() == Syntax::Named =>
        {
            let option = locate(source, named);
            let value = option
                .text()
                .strip_prefix("width: ")
                .and_then(|s| s.strip_suffix('%'))
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|n| (1..=100).contains(n) && format!("width: {n}%") == option.text())
                .ok_or_else(|| option.unsupported())?;
            Some(value)
        }
        _ => return Err(bad()),
    };
    Ok(Kind::Image {
        path: locate(source, file).image_path()?,
        width,
    })
}
