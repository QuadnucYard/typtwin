//! Write LaTeX markup without expanding declarations or opening files.

use typtwin_model::{Emission, Fragment, Kind, Markup};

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
        }
    }
}
