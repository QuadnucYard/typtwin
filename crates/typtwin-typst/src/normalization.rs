//! Report changes to authored Typst notation in source order.

use typtwin_model::{
    Diagnostic, FractionNotation, Kind, Markup, Math, Severity, Span, TypstFractionStyle, Value,
};

use crate::math::notation;

/// Report each change to fraction spelling or script grouping on return.
/// Walk parents before children so overlapping warnings stay in source order.
pub fn normalizations(body: &Markup, style: TypstFractionStyle) -> Vec<Diagnostic> {
    let mut warnings = Vec::new();
    for item in &body.0 {
        match &item.kind {
            Kind::Float(float) => warnings.extend(normalizations(&float.caption, style)),
            Kind::List(_, items) => {
                for bullet in items {
                    warnings.extend(normalizations(&bullet.body, style));
                }
            }
            Kind::Define {
                value: Value::Content(title),
                ..
            }
            | Kind::Styled(_, title)
            | Kind::Heading { title, .. } => warnings.extend(normalizations(title, style)),
            Kind::Define {
                value: Value::Formula(formula) | Value::Applied(formula),
                ..
            } => math_warnings(formula, style, None, &mut warnings),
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
        Math::Prime { base: argument, .. }
        | Math::Unary { argument, .. }
        | Math::Delimited { body: argument, .. } => {
            math_warnings(argument, style, None, warnings);
        }
        Math::Call { arguments, .. } => {
            for argument in arguments {
                math_warnings(argument, style, None, warnings);
            }
        }
        Math::Grid { parts, .. } | Math::Sequence { parts, .. } => {
            for (part, next) in notation::siblings(parts, style) {
                math_warnings(part, style, next, warnings);
            }
        }
        Math::Scripts { base, scripts, .. } => {
            math_warnings(
                base,
                style,
                scripts[0].marker.text().chars().next(),
                warnings,
            );
            for (script, grouped) in notation::script_groups(scripts, next, style) {
                match (&script.group, grouped) {
                    (Some(group), false) => warnings.push(canonical(
                        group,
                        "script returns without redundant parentheses",
                        "omit the grouping parentheses for an exact return",
                    )),
                    // A newly grouped slash already warns on its fraction.
                    (None, true)
                        if matches!(
                            script.value,
                            Math::Delimited { head: Some(_), .. } | Math::Symbol { .. }
                        ) =>
                    {
                        warnings.push(canonical(
                            script.value.span(),
                            "script returns with explicit grouping",
                            "parenthesize the entire script argument for an exact return",
                        ));
                    }
                    _ => {}
                }
                math_warnings(&script.value, style, None, warnings);
            }
        }

        Math::Use {
            group: Some(group), ..
        } if !notation::group_reference(next) => {
            warnings.push(canonical(
                group,
                "reference returns without redundant parentheses",
                "use the bare identifier after the hash for an exact return",
            ));
        }
        Math::Bare(_)
        | Math::Use { .. }
        | Math::Literal(_)
        | Math::Symbol { .. }
        | Math::Quoted { .. }
        | Math::Break(_) => {}
    }
}
