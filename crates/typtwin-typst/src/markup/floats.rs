//! Translate figure and table wrappers without opening their targets.

use typtwin_model::{Diagnostic, Emission, Float, Kind, Rules, Span, TypstFractionStyle};

use super::{read, write::emit};
use crate::syntax::{Node, Syntax, locate};

/// Match the concrete argument order as well as the registered path.
/// No helper or external file is needed to determine the counter.
pub(super) fn read_float(
    source: &Span,
    node: &Node<'_>,
    label: Span,
    rules: Rules<'_>,
) -> Result<Kind, Diagnostic> {
    let full = locate(source, node);
    let bad = || full.unsupported();
    let args = node.children().nth(1).ok_or_else(bad)?;
    let fields: Vec<_> = args
        .children()
        .filter(|n| n.kind() == Syntax::Named)
        .collect();
    let caption = fields
        .last()
        .and_then(|n| n.children().next_back())
        .filter(|n| n.kind() == Syntax::ContentBlock)
        .ok_or_else(bad)?;
    let content = caption
        .children()
        .nth(1)
        .filter(|n| n.kind() == Syntax::Markup && !n.is_empty())
        .ok_or_else(bad)?;
    let include = args
        .children()
        .find(|n| n.kind() == Syntax::ModuleInclude)
        .ok_or_else(bad)?;
    let target = locate(source, &include);
    let mapping = rules
        .floats
        .iter()
        .find(|f| target.text() == format!("include \"{}\"", f.typst))
        .ok_or_else(|| {
            target.error(
                "E_TARGET",
                "unregistered float target",
                "configure its path and kind",
            )
        })?;
    let newline = if full.text().starts_with("figure(\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut prefix = format!("figure({newline}");
    if let Some(scope) = &mapping.scope {
        prefix.push_str(&format!("  scope: \"{scope}\",{newline}"));
    }
    prefix.push_str(&format!("  placement: top,{newline}"));
    if mapping.explicit_kind {
        let kind = if mapping.table { "table" } else { "image" };
        prefix.push_str(&format!("  kind: {kind},{newline}"));
    }
    prefix.push_str("  caption: [");
    let suffix = format!("],{newline}  {},{newline})", target.text());
    if full
        .text()
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(&suffix))
        != Some(locate(source, &content).text())
        || !node.get().errors_and_warnings().0.is_empty()
    {
        return Err(bad());
    }
    Ok(Kind::Float(Box::new(Float {
        target: mapping.clone(),
        caption: read(source, rules, &content, false, 0)?,
        label,
        newline,
    })))
}

/// Restore explicit and implicit options without deriving any from the label.
pub(super) fn emit_float(
    float: &Float,
    span: &Span,
    out: &mut Emission,
    style: TypstFractionStyle,
) {
    let target = &float.target;
    let nl = float.newline;
    out.push("#figure(", span);
    if let Some(scope) = &target.scope {
        out.push(&format!("{nl}  scope: \"{scope}\","), span);
    }
    out.push(&format!("{nl}  placement: top,"), span);
    if target.explicit_kind {
        let kind = if target.table { "table" } else { "image" };
        out.push(&format!("{nl}  kind: {kind},"), span);
    }
    out.push(&format!("{nl}  caption: ["), span);
    emit(&float.caption, out, style);
    out.push(
        &format!("],{nl}  include \"{}\",{nl}) <", target.typst),
        span,
    );
    out.copy(&float.label);
    out.push(">", span);
}
