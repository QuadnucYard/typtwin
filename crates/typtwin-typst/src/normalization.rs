//! Report changes to authored Typst notation in source order.

use typtwin_model::{
    Diagnostic, FractionNotation, Kind, Markup, Math, Severity, Span, TypstFractionStyle,
};

use crate::math::notation;

/// Report each change to fraction spelling or script grouping on return.
/// Walk parents before children so overlapping warnings stay in source order.
pub fn normalizations(body: &Markup, style: TypstFractionStyle) -> Vec<Diagnostic> {
    let mut warnings = Vec::new();
    for item in &body.0 {
        match &item.kind {
            Kind::List(_, items) => {
                for bullet in items {
                    warnings.extend(normalizations(&bullet.body, style));
                }
            }
            Kind::Styled(_, title) | Kind::Heading { title, .. } => {
                warnings.extend(normalizations(title, style))
            }
            Kind::Equation { body, .. } => math_warnings(body, style, None, &mut warnings),
            _ => {}
        }
    }
    warnings
}

/// Locate a nonblocking change at the term whose notation changes.
fn canonical(span: &Span, message: &'static str, help: &'static str) -> Diagnostic {
    Diagnostic {
        code: "W_CANONICAL",
        severity: Severity::Warning,
        primary: span.clone(),
        path: None,
        related: None,
        message,
        help,
    }
}

/// Check only the current term's notation. A nested change should
/// not create a second warning on a canonical parent.
fn math_warnings(
    math: &Math,
    style: TypstFractionStyle,
    next: Option<char>,
    warnings: &mut Vec<Diagnostic>,
) {
    match math {
        Math::Fraction(frac) => {
            let notation = notation::fraction(frac, style, next);
            if frac.notation != Some(notation) {
                let message = match notation {
                    FractionNotation::Call => "fraction returns as a frac call",
                    FractionNotation::Slash { .. } => "fraction returns with slash notation",
                };
                warnings.push(canonical(
                    &frac.span,
                    message,
                    "use the selected Typst fraction style for an exact return",
                ));
            }
            math_warnings(&frac.numerator, style, None, warnings);
            let following = match notation {
                FractionNotation::Slash { right: false, .. } => next,
                _ => None,
            };
            math_warnings(&frac.denominator, style, following, warnings);
        }
        Math::Delimited { body: argument, .. } => {
            math_warnings(argument, style, None, warnings);
        }
        Math::Sequence { parts, .. } => {
            for (part, next) in notation::siblings(parts, style) {
                math_warnings(part, style, next, warnings);
            }
        }
        Math::Literal(_) | Math::Symbol { .. } => {}
    }
}
