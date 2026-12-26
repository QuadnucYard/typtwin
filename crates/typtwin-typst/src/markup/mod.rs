//! Read inline and block markup at concrete source boundaries.

mod comments;
mod definitions;
mod floats;
mod images;
mod write;

use typst_syntax::ast::Heading;
use typtwin_model::{
    Diagnostic, Item, Kind, ListItem, ListKind, Markup, Name, Rules, Span, Style,
    UnsupportedPolicy, inline_code,
};
pub use write::write;

use crate::{
    math,
    syntax::{Node, Syntax, locate, statement_start},
};

/// Preserve spacing even across an intentionally omitted expression.
pub(super) fn read(
    source: &Span,
    rules: Rules<'_>,
    parent: &Node<'_>,
    top: bool,
    start: usize,
) -> Result<Markup, Diagnostic> {
    let mut body = Markup::default();
    let mut nodes = parent.children();
    while let Some(node) = nodes.next() {
        let mut span = locate(source, &node);
        if node.offset() < start && span.range().end <= start {
            continue;
        }
        if node.offset() < start {
            // Typst can combine the header terminator with a blank line
            // or the next line's indentation in one whitespace token.
            span = source
                .slice(start..span.range().end)
                .expect("header terminator");
        }
        let kind = match node.kind() {
            Syntax::Text | Syntax::Space | Syntax::Parbreak | Syntax::SmartQuote => {
                prose(&mut body, span)?;
                continue;
            }
            Syntax::Equation => math::equation(source, rules.functions, &node, top)?,
            Syntax::BlockComment if top && span.starts_line() && span.ends_line() => {
                let item = comments::block(source, &span, &mut body)?;
                body.0.push(item);
                continue;
            }
            Syntax::Hash => {
                let expr = nodes.next().ok_or_else(|| span.unsupported())?;
                // Even when loss is permitted, an import can change the
                // meaning of every later name. A fragment has no source
                // of truth for those bindings.
                if expr.kind() == Syntax::ModuleImport {
                    return Err(statement_start(source, &span, &expr).error(
                        "E_IMPORT",
                        "an import needs an external scope",
                        "keep imports outside the standalone fragment",
                    ));
                }
                // The hash alone cannot delimit the expression. Refuse parser recovery
                // and keep the keyword location for the default blocking diagnostic.
                if expr.is_empty()
                    || (expr.kind() != Syntax::LetBinding
                        && !expr.get().errors_and_warnings().0.is_empty())
                    || expr.offset() != span.range().end
                {
                    return Err(statement_start(source, &span, &expr).unsupported());
                }
                let token = locate(source, &expr);
                let kind = match expr.kind() {
                    Syntax::LetBinding if top => {
                        let full = span.through(&token);
                        if let Some(template) =
                            rules.templates.iter().find(|t| t.source == full.text())
                        {
                            if !expr.get().errors_and_warnings().0.is_empty()
                                || !expr.children().any(|n| n.kind() == Syntax::Closure)
                                || !full.starts_line()
                                || !full.ends_line()
                            {
                                return Err(full.unsupported());
                            }
                            Kind::Template(template.clone())
                        } else {
                            definitions::definition(source, rules, &expr)?
                        }
                    }

                    Syntax::Ident => Kind::Use(Name::new(token.clone())),
                    Syntax::FuncCall
                        if top && token.text().starts_with("figure(") && span.starts_line() =>
                    {
                        let gap = nodes.next().ok_or_else(|| token.unsupported())?;
                        let label = nodes.next().ok_or_else(|| token.unsupported())?;
                        let key = locate(source, &label);
                        if locate(source, &gap).text() != " "
                            || label.kind() != Syntax::Label
                            || !key.ends_line()
                        {
                            return Err(key.unsupported());
                        }
                        let kind = floats::read_float(source, &expr, key.label_key()?, rules)?;
                        body.0.push(Item {
                            span: span.through(&key),
                            kind,
                        });
                        continue;
                    }
                    Syntax::FuncCall if token.text().starts_with("image(") => {
                        images::image(source, &expr)?
                    }
                    Syntax::FuncCall if !rules.templates.is_empty() => {
                        let mut parts = expr.children();
                        let name = locate(source, &parts.next().ok_or_else(|| span.unsupported())?);
                        let template = rules
                            .templates
                            .iter()
                            .find(|t| t.text && t.name == name.text())
                            .ok_or_else(|| span.unsupported())?;
                        let args = parts.next().ok_or_else(|| span.unsupported())?;
                        let args: Vec<_> = args.children().collect();
                        let [_, text, _] = args.as_slice() else {
                            return Err(token.unsupported());
                        };
                        if !expr.get().errors_and_warnings().0.is_empty()
                            || text.kind() != Syntax::Str
                        {
                            return Err(token.unsupported());
                        }
                        Kind::TextCall(template.clone(), locate(source, text).plain_argument()?)
                    }
                    _ if rules.options.unsupported == UnsupportedPolicy::Drop => Kind::Omitted,
                    _ => return Err(statement_start(source, &span, &expr).unsupported()),
                };
                span = span.through(&token);
                kind
            }
            Syntax::Link if rules.options.unsupported == UnsupportedPolicy::Drop => Kind::Omitted,
            Syntax::Shorthand if span.text() == "~" => Kind::NonbreakingSpace,
            Syntax::Linebreak => Kind::Linebreak,
            Syntax::LineComment if top && span.starts_line() => {
                let range = span.range();
                Kind::Comment(
                    span.slice(range.start + 2..range.end)
                        .expect("line comment"),
                )
            }
            Syntax::Heading if top => heading(source, rules, &node)?,
            Syntax::Strong | Syntax::Emph => {
                let children: Vec<_> = node.children().collect();
                let [open, inner, close] = children.as_slice() else {
                    return Err(span.unsupported());
                };
                if open.kind() != close.kind() || inner.kind() != Syntax::Markup || inner.is_empty()
                {
                    return Err(span.unsupported());
                }
                let style = if node.kind() == Syntax::Strong {
                    Style::Strong
                } else {
                    Style::Emphasis
                };
                Kind::Styled(style, read(source, rules, inner, false, 0)?)
            }
            Syntax::Raw => {
                let text = span
                    .text()
                    .strip_prefix('`')
                    .and_then(|s| s.strip_suffix('`'))
                    .filter(|text| inline_code(text))
                    .ok_or_else(|| span.unsupported())?;
                Kind::Code(text.into())
            }
            Syntax::ListItem | Syntax::EnumItem | Syntax::TermItem if top && span.starts_line() => {
                let children: Vec<_> = node.children().collect();
                let (family, inner, term) = match children.as_slice() {
                    [marker, gap, inner] if locate(source, gap).text() == " " => {
                        let family = match locate(source, marker).text() {
                            "-" => ListKind::Bullet,
                            "+" => ListKind::Numbered,
                            _ => return Err(span.unsupported()),
                        };
                        (family, inner, None)
                    }
                    [marker, gap, name, colon, space, inner]
                        if locate(source, marker).text() == "/"
                            && locate(source, gap).text() == " "
                            && locate(source, colon).text() == ":"
                            && locate(source, space).text() == " " =>
                    {
                        let term = locate(source, name);
                        term.check_term()?;
                        (ListKind::Term, inner, Some(term))
                    }
                    _ => return Err(span.unsupported()),
                };
                if inner.kind() != Syntax::Markup || inner.is_empty() {
                    return Err(span.unsupported());
                }
                let mut entry = ListItem {
                    gap: None,
                    term,
                    body: read(source, rules, inner, false, 0)?,
                };
                // Only a physical separator may join adjacent items of the same kind.
                if let [.., previous, gap] = body.0.as_mut_slice()
                    && let Kind::List(previous_kind, items) = &mut previous.kind
                    && *previous_kind == family
                    && matches!(gap.kind, Kind::Text)
                    && gap.span.text().bytes().all(|b| matches!(b, b'\n' | b'\r'))
                {
                    entry.gap = Some(gap.span.clone());
                    items.push(entry);
                    previous.span = previous.span.through(&span);
                    body.0.pop();
                    continue;
                }
                Kind::List(family, vec![entry])
            }
            Syntax::Label if top => {
                attach_label(&mut body, &span)?;
                continue;
            }
            Syntax::Ref if node.children().len() == 1 => {
                let key = span
                    .slice(span.range().start + 1..span.range().end)
                    .expect("reference key");
                key.check_key()?;
                Kind::Reference {
                    key,
                    citation: None,
                }
            }

            _ => return Err(span.unsupported()),
        };
        body.0.push(Item { span, kind });
    }
    Ok(body)
}

/// Split only literal markup leaves at characters that require TeX
/// escaping. A comment payload or math term must never enter this path.
fn prose(body: &mut Markup, span: Span) -> Result<(), Diagnostic> {
    let range = span.range();
    let mut start = range.start;
    for (offset, token) in span
        .text()
        .match_indices(['#', '$', '%', '&', '_', '{', '}', '~', '^', '\\'])
    {
        let at = range.start + offset;
        if token != "%" {
            return Err(span.at(at).unsupported());
        }
        if start < at {
            body.text(span.slice(start..at).expect("text before escape"));
        }
        body.0.push(Item {
            span: span.at(at),
            kind: Kind::Percent,
        });
        start = at + token.len();
    }
    if start < range.end {
        body.text(span.slice(start..range.end).expect("remaining text"));
    }
    Ok(())
}

/// Require a nonempty title and one space after the marker so a return trip
/// reproduces the exact heading. The parser keeps its terminator outside.
fn heading(source: &Span, rules: Rules<'_>, node: &Node<'_>) -> Result<Kind, Diagnostic> {
    let span = locate(source, node);
    let heading = node
        .get()
        .cast::<Heading>()
        .ok_or_else(|| span.unsupported())?;
    let children: Vec<_> = node.children().collect();
    let [marker, padding, title] = children.as_slice() else {
        return Err(span.error(
            "E_ARITY",
            "missing heading title",
            "supply a nonempty title",
        ));
    };
    let level = heading.depth().get();
    if level > 3 || marker.kind() != Syntax::HeadingMarker {
        return Err(locate(source, marker).unsupported());
    }
    if locate(source, padding).text() != " " || title.kind() != Syntax::Markup || title.is_empty() {
        return Err(locate(source, padding).unsupported());
    }
    Ok(Kind::Heading {
        level,
        title: read(source, rules, title, false, 0)?,
        label: None,
    })
}

/// Typst places the label outside the heading. Claim just the separating
/// space and label so a new line or a second label cannot change owners.
fn attach_label(body: &mut Markup, token: &Span) -> Result<(), Diagnostic> {
    let [.., heading, gap] = body.0.as_mut_slice() else {
        return Err(token.unsupported());
    };
    let Kind::Heading { label, .. } = &mut heading.kind else {
        return Err(token.unsupported());
    };
    if label.is_some() || gap.span.text() != " " || !token.ends_line() {
        return Err(token.unsupported());
    }
    *label = Some(token.label_key()?);
    heading.span = heading.span.through(token);
    body.0.pop();
    Ok(())
}
