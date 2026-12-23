//! Write LaTeX markup without expanding declarations or opening files.

use typtwin_model::{Emission, Fragment, Kind, Markup, Style};

use super::HEADINGS;

/// Emit the fragment with the original outer whitespace.
pub fn write(fragment: &Fragment) -> Emission {
    let mut out = Emission::default();
    emit(&fragment.body, &mut out);
    out
}

/// Emit sibling constructs without inserting separators.
fn emit(body: &Markup, out: &mut Emission) {
    for item in &body.0 {
        match &item.kind {
            Kind::Text => out.copy(&item.span),
            Kind::Omitted => out.omit(&item.span),
            Kind::NonbreakingSpace => out.push("~", &item.span),
            Kind::Percent => out.push(r"\%", &item.span),
            Kind::Linebreak => out.push(r"\\", &item.span),
            Kind::Comment(payload) => {
                let marker = if payload.text().starts_with(['!', '|']) {
                    "%!"
                } else {
                    "%"
                };
                out.push(marker, &item.span);
                out.copy(payload);
            }
            Kind::Heading { level, title } => {
                out.push(HEADINGS[level - 1], &item.span);
                out.push("{", &item.span);
                emit(title, out);
                out.push("}", &item.span);
            }
            Kind::Styled(style, inner) => {
                let mark = if *style == Style::Strong {
                    r"\textbf{"
                } else {
                    r"\emph{"
                };
                out.push(mark, &item.span);
                emit(inner, out);
                out.push("}", &item.span);
            }
            Kind::Code(code) => {
                out.push(r"\texttt{", &item.span);
                out.push(&code.replace('_', r"\_"), &item.span);
                out.push("}", &item.span);
            }
        }
    }
}
