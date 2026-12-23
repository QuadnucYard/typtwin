//! Emit notation from verified term boundaries.

use typtwin_model::{Emission, Language, Math};

/// Emit a complete term without consuming adjacent items.
pub(crate) fn emit(body: &Math, out: &mut Emission) {
    match body {
        Math::Literal(span) if span.text() == "%" => out.push(r"\%", span),
        Math::Literal(span) => out.copy(span),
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
                emit(head, out);
            }
            out.push(left, span);
            if *padded {
                out.push(" ", span);
            }
            emit(body, out);
            if *padded {
                out.push(" ", span);
            }
            out.push(right, span);
        }
        Math::Fraction(frac) => {
            out.push(r"\frac{", &frac.span);
            emit(&frac.numerator, out);
            out.push("}{", &frac.span);
            emit(&frac.denominator, out);
            out.push("}", &frac.span);
        }
        Math::Scripts { base, scripts, .. } => {
            emit(base, out);
            for script in scripts {
                out.copy(&script.marker);
                out.push("{", &script.marker);
                emit(&script.value, out);
                out.push("}", &script.marker);
            }
        }
        Math::Root { span, argument } => {
            out.push(r"\sqrt{", span);
            emit(argument, out);
            out.push("}", span);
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
        Math::Grid { span, parts } => {
            out.push(r"\begin{aligned}", span);
            for part in parts {
                emit(part, out);
            }
            out.push(r"\end{aligned}", span);
        }
        Math::Sequence { parts, .. } => {
            for part in parts {
                emit(part, out);
            }
        }
    }
}
