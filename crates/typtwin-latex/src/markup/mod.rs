//! Read commands only when their argument boundaries are known.

mod definitions;
mod floats;
mod images;
mod lists;
mod literal;
mod write;

use typtwin_model::{
    Diagnostic, Item, Kind, Markup, Rules, Span, Style, UnsupportedPolicy, inline_code,
};
pub use write::write;

use crate::{
    math,
    syntax::{Element, Syntax, argument, command, locate, tokens},
};

/// LaTeX names indexed by heading depth minus one.
const HEADINGS: [&str; 3] = [r"\section", r"\subsection", r"\subsubsection"];

/// Read siblings in order. Commands consume exactly their known arguments.
pub(super) fn read(
    source: &Span,
    nodes: &[Element],
    top: bool,
    rules: Rules<'_>,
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
                if rules.options.unsupported == UnsupportedPolicy::Drop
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
            Syntax::ItemCmd if span.text() == r"\includegraphics" => {
                body.0.push(images::image(source, span, &mut nodes)?)
            }
            Syntax::TokenComment if top && span.text().starts_with("%|") => {
                literal::block(source, span, &mut nodes, &mut body)?;
            }
            Syntax::ItemFormula => body.0.push(Item {
                kind: math::equation(source, node, top, rules)?,
                span,
            }),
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
            Syntax::ItemCmd if matches!(span.text(), r"\textbf" | r"\emph") => {
                let (group, contents) = argument(source, &mut nodes, span.range().end)?;
                let style = if span.text() == r"\textbf" {
                    Style::Strong
                } else {
                    Style::Emphasis
                };
                let inner = read(source, &contents, false, rules)?;
                body.0.push(Item {
                    span: span.through(&group),
                    kind: Kind::Styled(style, inner),
                });
            }
            Syntax::ItemCmd if span.text() == r"\texttt" => {
                let (group, _) = argument(source, &mut nodes, span.range().end)?;
                let raw = &group.text()[1..group.text().len() - 1];
                let code = raw.replace(r"\_", "_");
                if !inline_code(&code) || code.replace('_', r"\_") != raw {
                    return Err(group.unsupported());
                }
                body.0.push(Item {
                    span: span.through(&group),
                    kind: Kind::Code(code),
                });
            }
            Syntax::ItemCmd if top && span.text() == r"\begin" && span.starts_line() => {
                let float = nodes.first().is_some_and(|n| {
                    matches!(
                        locate(source, n).text(),
                        "{figure}" | "{figure*}" | "{table}" | "{table*}"
                    )
                });
                body.0.push(if float {
                    floats::read_float(source, span, &mut nodes, rules)?
                } else {
                    lists::list(source, span, &mut nodes, rules)?
                });
            }
            Syntax::ItemCmd if top && span.text() == r"\TsfRequire" => {
                let (group, _) = argument(source, &mut nodes, span.range().end)?;
                let key = group.plain_argument()?;
                let template = rules
                    .templates
                    .iter()
                    .find(|t| t.latex == key.text())
                    .ok_or_else(|| key.unsupported())?;
                body.0.push(Item {
                    span: span.through(&group),
                    kind: Kind::Template(template.clone()),
                });
            }
            Syntax::ItemCmd
                if rules.templates.iter().any(|t| {
                    t.text && Some(t.latex.as_str()) == span.text().strip_prefix('\\')
                }) =>
            {
                let template = rules
                    .templates
                    .iter()
                    .find(|t| t.latex == span.text()[1..])
                    .expect("matched template");
                let (group, _) = argument(source, &mut nodes, span.range().end)?;
                body.0.push(Item {
                    span: span.through(&group),
                    kind: Kind::TextCall(template.clone(), group.plain_argument()?),
                });
            }
            Syntax::ItemCmd if matches!(span.text(), r"\autoref" | r"\cite") => {
                let (group, _) = argument(source, &mut nodes, span.range().end)?;
                body.0.push(Item {
                    kind: Kind::Reference {
                        key: group.label_key()?,
                        citation: Some(span.text() == r"\cite"),
                    },
                    span: span.through(&group),
                });
            }
            Syntax::ItemCmd if top && span.text() == r"\newcommand" => {
                body.0
                    .push(definitions::definition(source, &span, rules, &mut nodes)?);
            }
            Syntax::ItemCmd => {
                let Some(index) = HEADINGS.iter().position(|&command| command == span.text())
                else {
                    // An empty group terminates a prose control word. Its
                    // declaration must already be visible at this position.
                    if let Some((end, rest)) = nodes.split_first()
                        && end.kind() == Syntax::ItemCurly
                        && locate(source, end).text() == "{}"
                    {
                        body.0.push(Item {
                            span: span.through(&locate(source, end)),
                            kind: Kind::Use(command(source, node)?),
                        });
                        nodes = rest;
                        continue;
                    }
                    return Err(span.error(
                        "E_UNKNOWN_COMMAND",
                        "unknown LaTeX command",
                        "use a supported command",
                    ));
                };
                if !top {
                    return Err(span.unsupported());
                }
                let (group, children) = argument(source, &mut nodes, span.range().end)?;
                let mut full = span.through(&group);
                let mut label = None;
                if let Some((next, rest)) = nodes.split_first()
                    && next.kind() == Syntax::ItemCmd
                    && locate(source, next).text() == r"\label"
                {
                    nodes = rest;
                    let (key, _) = argument(source, &mut nodes, locate(source, next).range().end)?;
                    label = Some(key.label_key()?);
                    full = span.through(&key);
                }
                // Typst headings own the rest of their line. Never absorb a
                // sibling into the title or leave the marker in running text.
                if !full.starts_line() || !full.ends_line() {
                    return Err(full.error(
                        "E_UNSUPPORTED",
                        "section must occupy its own line",
                        "place a line break before and after the section",
                    ));
                }
                let title = read(source, &children, false, rules)?;
                body.0.push(Item {
                    span: full,
                    kind: Kind::Heading {
                        level: index + 1,
                        title,
                        label,
                    },
                });
            }
            _ => literal::read(source, node, &mut body, top)?,
        }
    }
    Ok(body)
}
