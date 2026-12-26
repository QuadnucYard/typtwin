//! Emit editable Typst markup.

use typtwin_model::{
    Diagnostic, Emission, Fragment, Kind, ListKind, Markup, Math, Severity, Style,
    TypstFractionStyle, Value,
};

use crate::math;

/// Emit the fragment with the original outer whitespace.
pub fn write(fragment: &Fragment, import: Option<&str>, style: TypstFractionStyle) -> Emission {
    let mut out = Emission::default();
    emit(&fragment.body, &mut out, style);
    if let Some(path) = import {
        out.prepend(&crate::prefix(path, &out.text), &fragment.source);
    }
    out
}

/// Emit sibling constructs without inserting separators.
pub(super) fn emit(body: &Markup, out: &mut Emission, style: TypstFractionStyle) {
    for item in &body.0 {
        match &item.kind {
            Kind::Template(template) => out.push(&template.source, &item.span),
            Kind::TextCall(template, text) => {
                out.push("#", &item.span);
                out.push(&template.name, &item.span);
                out.push("(\"", &item.span);
                out.copy(text);
                out.push("\")", &item.span);
            }
            Kind::Use(name) => {
                out.push("#", &item.span);
                out.push(&name.resolved().typst, &name.span);
            }
            Kind::Define { name, value } => {
                out.push("#let ", &item.span);
                out.push(&name.resolved().typst, &name.span);
                match value {
                    Value::Content(content) => {
                        out.push(" = [", &item.span);
                        emit(content, out, style);
                        out.push("]", &item.span);
                    }
                    Value::Applied(call) => {
                        let Math::Call {
                            function,
                            arguments,
                            span,
                        } = call.as_ref()
                        else {
                            unreachable!("unary initializer")
                        };
                        out.push(" = ", span);
                        out.push(&function.typst, span);
                        out.push("($", span);
                        math::emit(&arguments[0], out, style);
                        out.push("$)", span);
                    }
                    Value::Formula(formula) => {
                        out.push(" = $", &item.span);
                        math::emit(formula, out, style);
                        out.push("$", &item.span);
                    }
                    Value::Integer(digits) => {
                        out.push(" = $", &item.span);
                        out.copy(digits);
                        out.push("$", &item.span);
                    }
                }
            }
            Kind::Equation { display, body } => {
                let (open, close) = if *display && !matches!(body, Math::Grid { cases: false, .. })
                {
                    ("$ ", " $")
                } else {
                    ("$", "$")
                };
                if item.span.text().starts_with(r"\(") {
                    out.warnings.push(Diagnostic {
                        code: "W_CANONICAL",
                        severity: Severity::Warning,
                        primary: item.span.clone(),
                        path: None,
                        related: None,
                        message: "inline math returns with dollar delimiters",
                        help: "use dollar delimiters for an exact return",
                    });
                }
                out.push(open, &item.span);
                math::emit(body, out, style);
                out.push(close, &item.span);
            }

            Kind::Float(float) => super::floats::emit_float(float, &item.span, out, style),
            Kind::Image { path, width } => {
                out.push("#image(\"", &item.span);
                out.copy(path);
                out.push("\"", &item.span);
                if let Some(width) = width {
                    out.push(&format!(", width: {width}%"), &item.span);
                }
                out.push(")", &item.span);
            }
            Kind::Text => out.copy(&item.span),
            Kind::Omitted => out.omit(&item.span),
            Kind::NonbreakingSpace => out.push("~", &item.span),
            Kind::Percent => out.push("%", &item.span),
            Kind::Linebreak => out.push(r"\", &item.span),
            Kind::Block(lines) => {
                for line in lines {
                    out.copy(line);
                }
            }
            Kind::Comment(payload) => {
                out.push("//", &item.span);
                out.copy(payload);
            }
            Kind::Heading {
                level,
                title,
                label,
            } => {
                out.push(["= ", "== ", "=== "][level - 1], &item.span);
                emit(title, out, style);
                if let Some(key) = label {
                    out.push(" <", key);
                    out.copy(key);
                    out.push(">", key);
                }
            }
            Kind::Styled(format, inner) => {
                let mark = if *format == Style::Strong { "*" } else { "_" };
                out.push(mark, &item.span);
                emit(inner, out, style);
                out.push(mark, &item.span);
            }
            Kind::Code(code) => {
                out.push("`", &item.span);
                out.push(code, &item.span);
                out.push("`", &item.span);
            }
            Kind::List(kind, items) => {
                for entry in items {
                    if let Some(gap) = &entry.gap {
                        out.copy(gap);
                    }
                    match kind {
                        ListKind::Bullet => out.push("- ", &item.span),
                        ListKind::Numbered => out.push("+ ", &item.span),
                        ListKind::Term => {
                            out.push("/ ", &item.span);
                            out.copy(entry.term.as_ref().expect("term item"));
                            out.push(": ", &item.span);
                        }
                    }
                    emit(&entry.body, out, style);
                }
            }
            Kind::Reference { key, .. } => {
                out.push("@", &item.span);
                out.copy(key);
            }
        }
    }
}
