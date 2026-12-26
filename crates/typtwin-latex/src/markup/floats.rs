//! Checked figure and table wrappers. External targets stay opaque.

use typtwin_model::{
    Diagnostic, Emission, Float, FloatTarget, Item, Kind, Rules, Span, TranslationOptions,
};

use super::{read, write::emit};
use crate::syntax::{Element, argument, locate};

/// Validate all structural tokens at sibling depth. Commands inside a
/// caption cannot close the float or supply a different target or label.
pub(super) fn read_float(
    source: &Span,
    open: Span,
    nodes: &mut &[Element],
    rules: Rules<'_>,
) -> Result<Item, Diagnostic> {
    let (name, _) = argument(source, nodes, open.range().end)?;
    let table = matches!(name.text(), "{table}" | "{table*}");
    let take = |nodes: &mut &[Element], expected: &str| -> Result<Span, Diagnostic> {
        let (first, rest) = nodes.split_first().ok_or_else(|| open.unsupported())?;
        let at = locate(source, first);
        if !expected.is_empty() && at.text() != expected {
            return Err(at.unsupported());
        }
        *nodes = rest;
        Ok(at)
    };
    for token in ["[", "t", "]"] {
        take(nodes, token)?;
    }
    let ending = take(nodes, "")?;
    let newline = match ending.text() {
        "\n" => "\n",
        "\r\n" => "\r\n",
        _ => return Err(ending.unsupported()),
    };
    take(nodes, "  ")?;
    take(nodes, r"\centering")?;
    let mut target = None;
    let mut caption = None;
    for is_caption in [table, !table] {
        take(nodes, newline)?;
        take(nodes, "  ")?;
        if is_caption {
            let cmd = take(nodes, r"\caption")?;
            let (_, inner) = argument(source, nodes, cmd.range().end)?;
            let cmd = take(nodes, r"\label")?;
            let (key, _) = argument(source, nodes, cmd.range().end)?;
            caption = Some((read(source, &inner, false, rules)?, key.label_key()?));
        } else {
            let cmd = take(nodes, r"\input")?;
            let (path, _) = argument(source, nodes, cmd.range().end)?;
            let mapping = rules
                .floats
                .iter()
                .find(|f| f.latex == path.text()[1..path.text().len() - 1])
                .ok_or_else(|| {
                    path.error(
                        "E_TARGET",
                        "unregistered float target",
                        "configure its path and kind",
                    )
                })?;
            if name.text() != format!("{{{}}}", environment(mapping)) {
                return Err(name.unsupported());
            }
            target = Some(mapping.clone());
        }
    }
    take(nodes, newline)?;
    take(nodes, r"\end")?;
    let end = take(nodes, name.text())?;
    if !end.ends_line() {
        return Err(end.unsupported());
    }
    let (caption, label) = caption.expect("one caption");
    Ok(Item {
        span: open.through(&end),
        kind: Kind::Float(Box::new(Float {
            target: target.expect("one include"),
            caption,
            label,
            newline,
        })),
    })
}

/// Keep a table caption above the call and a figure caption below it.
pub(super) fn emit_float(
    float: &Float,
    span: &Span,
    out: &mut Emission,
    options: TranslationOptions,
) {
    let env = environment(&float.target);
    let nl = float.newline;
    out.push(&format!("\\begin{{{env}}}[t]{nl}  \\centering"), span);
    for caption in [float.target.table, !float.target.table] {
        if caption {
            out.push(&format!("{nl}  \\caption{{"), span);
            emit(&float.caption, out, options);
            out.push(r"}\label{", span);
            out.copy(&float.label);
            out.push("}", span);
        } else {
            out.push(&format!("{nl}  \\input{{{}}}", float.target.latex), span);
        }
    }
    out.push(&format!("{nl}\\end{{{env}}}"), span);
}

/// The environment fixes both the counter and the column span.
fn environment(target: &FloatTarget) -> &'static str {
    match (target.table, target.scope.as_deref() == Some("parent")) {
        (false, false) => "figure",
        (false, true) => "figure*",
        (true, false) => "table",
        (true, true) => "table*",
    }
}
