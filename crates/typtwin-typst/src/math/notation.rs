//! Choose grouping and fraction spelling for both emission and warnings.

use typtwin_model::{
    Fraction, FractionNotation, Math, Script, TypstFractionStyle, decimal, is_integer,
    is_math_literal,
};

/// Use the same decision for output and normalization diagnostics.
/// Typst associates successive slashes to the left, so only a fraction
/// in the denominator needs its own parentheses under the slash policy.
pub(crate) fn fraction(
    frac: &Fraction,
    style: TypstFractionStyle,
    next: Option<char>,
) -> FractionNotation {
    // A bare visible pair needs an outer group because the slash would
    // otherwise strip it. A call retains its own parentheses.
    let needs_group = |term: &Math| {
        matches!(
            term,
            Math::Sequence { .. } | Math::Delimited { head: None, .. }
        )
    };
    let simple = |term: &Math| !needs_group(term) && !matches!(term, Math::Fraction(_));
    match style {
        TypstFractionStyle::Frac => FractionNotation::Call,
        TypstFractionStyle::Auto if !simple(&frac.numerator) || !simple(&frac.denominator) => {
            FractionNotation::Call
        }
        TypstFractionStyle::Auto | TypstFractionStyle::Slash => FractionNotation::Slash {
            left: needs_group(&frac.numerator),
            right: !simple(&frac.denominator) || absorbs(&frac.denominator, next),
        },
    }
}

/// Identify the first emitted character when it could extend a preceding
/// script. LaTeX control words and Typst identifiers have different starts.
fn leading(term: &Math, style: TypstFractionStyle) -> Option<char> {
    match term {
        Math::Literal(span) => span.text().chars().next(),
        Math::Quoted { operator, .. } => Some(if *operator { 'o' } else { '"' }),
        Math::Bare(name) => name.resolved().typst.chars().next(),
        Math::Symbol { symbol, .. } => symbol.typst.chars().next(),
        Math::Delimited { head, .. } => head.as_deref().map_or(Some('('), |h| leading(h, style)),
        Math::Prime { base, .. } | Math::Scripts { base, .. } => leading(base, style),
        Math::Call { function, .. } => function.typst.chars().next(),
        Math::Unary { function, .. } => function.name().chars().next(),
        Math::Fraction(frac) => match fraction(frac, style, None) {
            FractionNotation::Call => Some('f'),
            FractionNotation::Slash { left: true, .. } => Some('('),
            FractionNotation::Slash { .. } => leading(&frac.numerator, style),
        },
        Math::Use { .. } | Math::Grid { .. } | Math::Break(_) | Math::Sequence { .. } => None,
    }
}

/// Look ahead just one sibling. An intervening space terminates a token.
pub(crate) fn siblings(
    parts: &[Math],
    style: TypstFractionStyle,
) -> impl Iterator<Item = (&Math, Option<char>)> {
    parts.iter().enumerate().map(move |(index, part)| {
        let next = parts.get(index + 1).and_then(|term| leading(term, style));
        (part, next)
    })
}

/// Typst joins an adjacent opening parenthesis to a bare letter but
/// leaves it outside a numeric term.
fn absorbs(term: &Math, next: Option<char>) -> bool {
    let Some(c) = next else { return false };
    match term {
        Math::Literal(span) if is_integer(span.text()) || decimal(span.text()) => {
            c.is_ascii_digit()
        }
        Math::Literal(span) => {
            is_math_literal(span.text()) && (c.is_ascii_alphanumeric() || c == '(')
        }
        Math::Use { .. } => c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '('),
        Math::Bare(_) | Math::Symbol { .. } => c.is_ascii_alphanumeric() || c == '(',
        _ => false,
    }
}

/// In code mode a following token can extend the name or start a call.
/// Group just the identifier to end code mode before this character.
pub(crate) fn group_reference(next: Option<char>) -> bool {
    next.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '('))
}

/// A script must consume exactly its own argument. In particular, a
/// following digit extends a number, while a letter starts a new term.
pub(crate) fn script_groups(
    scripts: &[Script],
    next: Option<char>,
    style: TypstFractionStyle,
) -> impl Iterator<Item = (&Script, bool)> {
    scripts.iter().enumerate().map(move |(index, script)| {
        let after = scripts
            .get(index + 1)
            .map_or(next, |s| s.marker.text().chars().next());
        let grouped = match &script.value {
            // Even when the parser implicitly attaches all of f(b),
            // show its scope to distinguish it from a_(f)(b).
            Math::Sequence { .. } | Math::Scripts { .. } | Math::Delimited { .. } => true,
            Math::Fraction(frac) => {
                matches!(fraction(frac, style, None), FractionNotation::Slash { .. })
            }
            value => absorbs(value, after),
        };
        (script, grouped)
    })
}
