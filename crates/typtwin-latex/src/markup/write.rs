//! Write LaTeX markup without expanding declarations or opening files.

use typtwin_model::{Emission, Fragment, Kind, ListKind, Markup, Style, TranslationOptions, Value};

use super::HEADINGS;
use crate::math;

/// Emit the fragment with the original outer whitespace.
pub fn write(fragment: &Fragment, options: TranslationOptions) -> Emission {
    let mut out = Emission::default();
    emit(&fragment.body, &mut out, options);
    out
}

/// Emit sibling constructs without inserting separators.
pub(super) fn emit(body: &Markup, out: &mut Emission, options: TranslationOptions) {
    for item in &body.0 {
        match &item.kind {
            Kind::Template(template) => {
                out.push(r"\TsfRequire{", &item.span);
                out.push(&template.latex, &item.span);
                out.push("}", &item.span);
            }
            Kind::TextCall(template, text) => {
                out.push(r"\", &item.span);
                out.push(&template.latex, &item.span);
                out.push("{", &item.span);
                out.copy(text);
                out.push("}", &item.span);
            }
            Kind::Use(name) => {
                out.push(r"\", &item.span);
                out.push(&name.resolved().latex, &name.span);
                out.push("{}", &item.span);
            }
            Kind::Define { name, value } => {
                out.push(r"\newcommand{\", &item.span);
                out.push(&name.resolved().latex, &name.span);
                out.push("}{", &item.span);
                match value {
                    Value::Content(content) => emit(content, out, options),
                    Value::Applied(call) => {
                        out.push(r"\ensuremath{{", &item.span);
                        math::emit(call, out, options);
                        out.push("}}", &item.span);
                    }
                    Value::Formula(formula) => {
                        out.push(r"\ensuremath{", &item.span);
                        math::emit(formula, out, options);
                        out.push("}", &item.span);
                    }
                    Value::Integer(digits) => {
                        out.push(r"\ensuremath{", &item.span);
                        out.copy(digits);
                        out.push("}", &item.span);
                    }
                }
                out.push("}", &item.span);
            }
            Kind::Equation { display, body } => {
                let (open, close) = if *display { (r"\[", r"\]") } else { ("$", "$") };
                out.push(open, &item.span);
                math::emit(body, out, options);
                out.push(close, &item.span);
            }

            Kind::Float(float) => super::floats::emit_float(float, &item.span, out, options),
            Kind::Image { path, width } => {
                out.push(r"\includegraphics", &item.span);
                if let Some(percent) = width {
                    out.push(
                        &format!(
                            r"[width={}\linewidth]",
                            super::images::image_width(*percent)
                        ),
                        &item.span,
                    );
                }
                out.push("{", &item.span);
                out.copy(path);
                out.push("}", &item.span);
            }
            Kind::Text => out.copy(&item.span),
            Kind::Omitted => out.omit(&item.span),
            Kind::NonbreakingSpace => out.push("~", &item.span),
            Kind::Percent => out.push(r"\%", &item.span),
            Kind::Linebreak => out.push(r"\\", &item.span),
            Kind::Block(lines) => {
                for line in lines {
                    out.push("%|", line);
                    out.copy(line);
                }
            }
            Kind::Comment(payload) => {
                let marker = if payload.text().starts_with(['!', '|']) {
                    "%!"
                } else {
                    "%"
                };
                out.push(marker, &item.span);
                out.copy(payload);
            }
            Kind::Heading {
                level,
                title,
                label,
            } => {
                out.push(HEADINGS[level - 1], &item.span);
                out.push("{", &item.span);
                emit(title, out, options);
                out.push("}", &item.span);
                if let Some(key) = label {
                    out.push(r"\label{", key);
                    out.copy(key);
                    out.push("}", key);
                }
            }
            Kind::Styled(style, inner) => {
                let mark = if *style == Style::Strong {
                    r"\textbf{"
                } else {
                    r"\emph{"
                };
                out.push(mark, &item.span);
                emit(inner, out, options);
                out.push("}", &item.span);
            }
            Kind::Code(code) => {
                out.push(r"\texttt{", &item.span);
                out.push(&code.replace('_', r"\_"), &item.span);
                out.push("}", &item.span);
            }
            Kind::List(kind, items) => {
                let env = match kind {
                    ListKind::Bullet => "itemize",
                    ListKind::Numbered => "enumerate",
                    ListKind::Term => "description",
                };
                out.push(&format!(r"\begin{{{env}}}"), &item.span);
                for entry in items {
                    if let Some(gap) = &entry.gap {
                        out.copy(gap);
                    }
                    out.push(r"\item", &item.span);
                    if let Some(term) = &entry.term {
                        out.push("[", term);
                        out.copy(term);
                        out.push("]", term);
                    }
                    out.push(" ", &item.span);
                    emit(&entry.body, out, options);
                }
                out.push(&format!(r"\end{{{env}}}"), &item.span);
            }
            Kind::Reference { key, citation } => {
                out.push(
                    if citation.expect("resolved reference") {
                        r"\cite{"
                    } else {
                        r"\autoref{"
                    },
                    &item.span,
                );
                out.copy(key);
                out.push("}", &item.span);
            }
        }
    }
}
