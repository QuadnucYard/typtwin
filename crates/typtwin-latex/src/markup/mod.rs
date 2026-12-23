//! Read commands only when their argument boundaries are known.

mod literal;
mod write;

use typtwin_model::{Diagnostic, Item, Kind, Markup, Span, UnsupportedPolicy};
pub use write::write;

use crate::syntax::{Element, Syntax, argument, locate, tokens};

/// Read siblings in order. Commands consume exactly their known arguments.
pub(super) fn read(
    source: &Span,
    nodes: &[Element],
    top: bool,
    policy: UnsupportedPolicy,
) -> Result<Markup, Diagnostic> {
    let mut body = Markup::default();
    let flat = tokens(nodes);
    let mut nodes = flat.as_slice();
    while let Some((node, rest)) = nodes.split_first() {
        nodes = rest;
        let span = locate(source, node);
        match node.kind() {
            // The nonexpanding parser leaves arguments as siblings. Unknown
            // commands have no reliable extent, even in drop mode.
            Syntax::ItemCmd
                if policy == UnsupportedPolicy::Drop
                    && matches!(span.text(), r"\documentclass" | r"\usepackage" | r"\textit") =>
            {
                let (group, _) = argument(source, &mut nodes, span.range().end)?;
                if !group.text()[1..group.text().len() - 1]
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | ','))
                {
                    return Err(group.unsupported());
                }
                body.0.push(Item {
                    span: span.through(&group),
                    kind: Kind::Omitted,
                });
            }
            Syntax::TokenTilde => body.0.push(Item {
                span,
                kind: Kind::NonbreakingSpace,
            }),
            Syntax::ItemCmd if span.text() == r"\%" => {
                body.0.push(Item {
                    span,
                    kind: Kind::Percent,
                });
            }
            Syntax::ItemNewLine if span.text() == r"\\" => {
                // A following optional spacing argument or star belongs to the break.
                let suffix = &source.text()[span.range().end..];
                if suffix.trim_start().starts_with(['[', '*'])
                    || suffix.starts_with(|c: char| !c.is_whitespace())
                {
                    return Err(span.unsupported());
                }
                body.0.push(Item {
                    span,
                    kind: Kind::Linebreak,
                });
            }
            Syntax::ItemCmd => {
                return Err(span.error(
                    "E_UNKNOWN_COMMAND",
                    "unknown LaTeX command",
                    "use a supported command",
                ));
            }
            _ => literal::read(source, node, &mut body, top)?,
        }
    }
    Ok(body)
}
