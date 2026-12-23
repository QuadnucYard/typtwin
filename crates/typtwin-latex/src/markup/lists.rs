//! Read item boundaries without consuming commands inside an item body.

use typtwin_model::{Diagnostic, Item, Kind, ListItem, ListKind, Span, UnsupportedPolicy};

use super::read;
use crate::syntax::{Element, Syntax, argument, locate};

/// Parse a flat list at sibling depth. A command inside an argument
/// cannot end an item. Keep line separators outside the preceding body.
pub(super) fn list(
    source: &Span,
    open: Span,
    nodes: &mut &[Element],
    policy: UnsupportedPolicy,
) -> Result<Item, Diagnostic> {
    let (name, _) = argument(source, nodes, open.range().end)?;
    let family = match name.text() {
        "{itemize}" => ListKind::Bullet,
        "{enumerate}" => ListKind::Numbered,
        _ => return Err(name.unsupported()),
    };
    let mut items = vec![];
    let mut gap = None;
    loop {
        let [marker, padding, rest @ ..] = *nodes else {
            return Err(open.unsupported());
        };
        let command = locate(source, marker);
        if command.text() != r"\item" || locate(source, padding).text() != " " {
            return Err(command.unsupported());
        }
        let end = rest
            .iter()
            .position(|n| matches!(locate(source, n).text(), r"\item" | r"\end"))
            .ok_or_else(|| command.unsupported())?;
        let (mut inner, tail) = rest.split_at(end);
        let next = locate(source, &tail[0]);
        let mut following = None;
        if next.text() == r"\item" {
            let Some((line, content)) = inner.split_last() else {
                return Err(next.unsupported());
            };
            if line.kind() != Syntax::TokenLineBreak {
                return Err(next.unsupported());
            }
            following = Some(locate(source, line));
            inner = content;
        }
        if inner.is_empty() || locate(source, &inner[0]).text() == "[" {
            return Err(command.unsupported());
        }
        items.push(ListItem {
            gap,
            body: read(source, inner, false, policy)?,
        });
        if next.text() == r"\end" {
            *nodes = &tail[1..];
            let (close, _) = argument(source, nodes, next.range().end)?;
            if close.text() != name.text() || !close.ends_line() {
                return Err(close.unsupported());
            }
            return Ok(Item {
                span: open.through(&close),
                kind: Kind::List(family, items),
            });
        }
        gap = following;
        *nodes = tail;
    }
}
