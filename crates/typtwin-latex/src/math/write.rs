//! Emit notation from verified term boundaries.

use typtwin_model::{Emission, Language, Math, TranslationOptions};

/// Emit a complete term without consuming adjacent items.
pub(crate) fn emit(body: &Math, out: &mut Emission, options: TranslationOptions) {
    match body {
        Math::Literal(span) if span.text() == "%" => out.push(r"\%", span),
        Math::Literal(span) => out.copy(span),
        Math::Bare(name) | Math::Use { name, .. } => {
            out.push(r"\", &name.span);
            out.push(&name.resolved().latex, &name.span);
        }
        Math::Symbol { symbol, span } => {
            out.push(r"\", span);
            out.push(symbol.latex, span);
        }
        Math::Delimited {
            span,
            head,
            body,
            fence,
            padded,
        } => {
            let (left, right) = fence.pair(Language::Latex);
            if let Some(head) = head {
                emit(head, out, options);
            }
            out.push(left, span);
            if *padded {
                out.push(" ", span);
            }
            emit(body, out, options);
            if *padded {
                out.push(" ", span);
            }
            out.push(right, span);
        }
        Math::Call {
            span,
            function,
            arguments,
        } => {
            out.push(r"\", span);
            out.push(&function.latex, span);
            for argument in arguments {
                out.push("{", span);
                emit(argument, out, options);
                out.push("}", span);
            }
        }
        Math::Fraction(frac) => {
            out.push(r"\frac{", &frac.span);
            emit(&frac.numerator, out, options);
            out.push("}{", &frac.span);
            emit(&frac.denominator, out, options);
            out.push("}", &frac.span);
        }
        Math::Prime { base, span } => {
            emit(base, out, options);
            out.push("'", span);
        }
        Math::Scripts { base, scripts, .. } => {
            emit(base, out, options);
            for script in scripts {
                out.copy(&script.marker);
                out.push("{", &script.marker);
                emit(&script.value, out, options);
                out.push("}", &script.marker);
            }
        }
        Math::Unary {
            function,
            span,
            argument,
        } => {
            if !options.latex_compat
                && let Some((open, close)) = super::delimiters::unary_pair(*function)
            {
                out.push(open, span);
                // The closing letter of a control word must stay separate
                // from a leading variable inside the fence.
                if open.ends_with(|c: char| c.is_ascii_alphabetic()) && starts_with_letter(argument)
                {
                    out.push(" ", span);
                }
                emit(argument, out, options);
                out.push(close, span);
            } else {
                out.push(r"\", span);
                out.push(function.latex(), span);
                out.push("{", span);
                emit(argument, out, options);
                out.push("}", span);
            }
        }
        Math::Quoted {
            operator,
            span,
            text,
        } => {
            out.push(
                if *operator {
                    r"\operatorname{"
                } else {
                    r"\text{"
                },
                span,
            );
            out.copy(text);
            out.push("}", span);
        }
        Math::Break(span) => out.push(r"\\", span),
        Math::Grid { span, cases, parts } => {
            let (open, close) = if *cases {
                (r"\begin{cases}", r"\end{cases}")
            } else {
                (r"\begin{aligned}", r"\end{aligned}")
            };
            out.push(open, span);
            siblings(parts, out, options);
            out.push(close, span);
        }
        Math::Sequence { parts, .. } => siblings(parts, out, options),
    }
}

/// End a control word before an adjacent letter without adding whitespace
/// to the authored expression. Both readers must see two separate terms.
fn siblings(parts: &[Math], out: &mut Emission, options: TranslationOptions) {
    let mut terms = parts.iter().peekable();
    while let Some(term) = terms.next() {
        emit(term, out, options);
        if matches!(term, Math::Bare(_) | Math::Symbol { .. } | Math::Use { .. })
            && terms.peek().is_some_and(|next| starts_with_letter(next))
        {
            out.push("{}", term.span());
        }
    }
}

/// An attachment or implicit call inherits its first byte from the base.
fn starts_with_letter(term: &Math) -> bool {
    match term {
        Math::Sequence { parts, .. } => parts.first().is_some_and(starts_with_letter),
        Math::Literal(span) => span.text().starts_with(|c: char| c.is_ascii_alphabetic()),
        Math::Prime { base, .. } | Math::Scripts { base, .. } => starts_with_letter(base),
        Math::Delimited { head, .. } => head.as_deref().is_some_and(starts_with_letter),
        _ => false,
    }
}
