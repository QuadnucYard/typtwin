//! Read value declarations without expanding their bodies.

use typtwin_model::{Diagnostic, Item, Kind, Span, UnsupportedPolicy, Value};

use super::read;
use crate::syntax::{Element, argument, command};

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
    let value = Value::Content(read(source, &contents, false, policy)?);
    Ok(Item {
        span: start.through(&body),
        kind: Kind::Define { name, value },
    })
}
