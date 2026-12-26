//! Read value declarations without expanding their bodies.

use typtwin_model::{Diagnostic, Item, Kind, Math, Rules, Span, Value, is_integer};

use super::read;
use crate::{
    math,
    syntax::{Element, Syntax, argument, command, locate},
};

/// Read a value declaration without expanding its body. Both outer groups
/// must be complete, with no extra arguments.
pub(super) fn definition(
    source: &Span,
    start: &Span,
    rules: Rules<'_>,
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
                value: Value::Content(read(source, &contents, false, rules)?),
            },
        });
    }
    let mut rest = rest;
    let (group, value) = argument(source, &mut rest, control.range().end)?;
    if !rest.is_empty() {
        return Err(group.unsupported());
    }
    let inner = group
        .slice(group.range().start + 1..group.range().end - 1)
        .expect("braced value");
    let value = if matches!(value.as_slice(), [node] if node.kind()==Syntax::ItemCurly) {
        let mut nodes = value.as_slice();
        let (nested, contents) = argument(source, &mut nodes, inner.range().start)?;
        let call = math::sequence(source, &contents, nested.range().start + 1, 0, rules)?;
        if !matches!(&call, Math::Call { arguments, .. } if arguments.len() == 1) {
            return Err(nested.unsupported());
        }
        Value::Applied(Box::new(call))
    } else if is_integer(inner.text()) {
        Value::Integer(inner)
    } else {
        Value::Formula(Box::new(math::sequence(
            source,
            &value,
            inner.range().start,
            0,
            rules,
        )?))
    };
    Ok(Item {
        span: start.through(&body),
        kind: Kind::Define { name, value },
    })
}
