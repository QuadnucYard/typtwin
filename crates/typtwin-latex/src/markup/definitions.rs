//! Read value declarations without expanding their bodies.

use typtwin_model::{Diagnostic, Item, Kind, Span, UnsupportedPolicy, Value, is_integer};

use super::read;
use crate::syntax::{Element, Syntax, argument, command, locate};

/// Read a value declaration without expanding its body. Both outer groups
/// must be complete, with no extra arguments.
pub(super) fn definition(
    source: &Span,
    start: &Span,
    policy: UnsupportedPolicy,
    nodes: &mut &[Element],
) -> Result<Item, Diagnostic> {
    let (head, names) = argument(source, nodes, start.range().end)?;
    let [name] = names.as_slice() else {
        return Err(head.unsupported());
    };
    let name = command(source, name)?;
    let (body, contents) = argument(source, nodes, head.range().end)?;
    let [wrapper, rest @ ..] = contents.as_slice() else {
        return Err(body.unsupported());
    };
    let control = locate(source, wrapper);
    if wrapper.kind() != Syntax::ItemCmd || control.text() != r"\ensuremath" {
        return Ok(Item {
            span: start.through(&body),
            kind: Kind::Define {
                name,
                value: Value::Content(read(source, &contents, false, policy)?),
            },
        });
    }
    let mut rest = rest;
    let (group, _) = argument(source, &mut rest, control.range().end)?;
    if !rest.is_empty() {
        return Err(group.unsupported());
    }
    let inner = group
        .slice(group.range().start + 1..group.range().end - 1)
        .expect("braced value");
    if !is_integer(inner.text()) {
        return Err(inner.unsupported());
    }
    let value = Value::Integer(inner);
    Ok(Item {
        span: start.through(&body),
        kind: Kind::Define { name, value },
    })
}
