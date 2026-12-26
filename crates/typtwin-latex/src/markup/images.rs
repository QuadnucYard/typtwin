//! Pair graphics paths and exact line-width percentages.

use typtwin_model::{Diagnostic, Item, Kind, Span};

use crate::syntax::{Element, argument, locate};

/// Consume a single graphics command, rejecting arbitrary option lists.
pub(super) fn image(source: &Span, cmd: Span, nodes: &mut &[Element]) -> Result<Item, Diagnostic> {
    let mut end = cmd.range().end;
    let width = if let [open, value, line, close, rest @ ..] = *nodes
        && locate(source, open).text() == "["
    {
        let at = locate(source, value);
        if locate(source, line).text() != r"\linewidth" || locate(source, close).text() != "]" {
            return Err(at.unsupported());
        }
        let percent = (1..=100)
            .find(|&n| at.text() == format!("width={}", image_width(n)))
            .ok_or_else(|| at.unsupported())?;
        end = locate(source, close).range().end;
        *nodes = rest;
        Some(percent)
    } else {
        None
    };
    let (group, _) = argument(source, nodes, end)?;
    Ok(Item {
        span: cmd.through(&group),
        kind: Kind::Image {
            path: group.image_path()?,
            width,
        },
    })
}

/// Spell the exact fraction of the current line without floating point.
pub(super) fn image_width(percent: u8) -> String {
    if percent == 100 {
        return "1".into();
    }
    format!("0.{percent:02}").trim_end_matches('0').into()
}
