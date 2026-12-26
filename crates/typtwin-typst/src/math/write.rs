//! Emit notation from verified term boundaries.

use typtwin_model::{Emission, FractionNotation, Language, Math, TypstFractionStyle};

use super::notation::{fraction, script_groups, siblings};

/// Emit an entire argument or formula with no following sibling.
pub(crate) fn emit(body: &Math, out: &mut Emission, style: TypstFractionStyle) {
    emit_term(body, out, style, None);
}

/// Pass the next token to the last script in a compact math sequence.
fn emit_term(body: &Math, out: &mut Emission, style: TypstFractionStyle, next: Option<char>) {
    match body {
        Math::Literal(span) if span.text() == "/" => out.push(r"\/", span),
        Math::Literal(span) => out.copy(span),
        Math::Symbol { span, symbol } => out.push(symbol.typst, span),
        Math::Delimited {
            span,
            head,
            body,
            fence,
            padded,
        } => {
            let (left, right) = fence.pair(Language::Typst);
            if let Some(head) = head {
                emit(head, out, style);
            }
            out.push(left, span);
            if *padded {
                out.push(" ", span);
            }
            emit(body, out, style);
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
            out.push(&function.typst, span);
            out.push("(", span);
            for (index, argument) in arguments.iter().enumerate() {
                if index != 0 {
                    out.push(", ", span);
                }
                emit(argument, out, style);
            }
            out.push(")", span);
        }
        Math::Fraction(frac) => match fraction(frac, style, next) {
            FractionNotation::Call => {
                out.push("frac(", &frac.span);
                emit(&frac.numerator, out, style);
                out.push(", ", &frac.span);
                emit(&frac.denominator, out, style);
                out.push(")", &frac.span);
            }
            FractionNotation::Slash { left, right } => {
                emit_operand(&frac.numerator, left, None, out, style);
                out.push(" / ", &frac.span);
                emit_operand(&frac.denominator, right, next, out, style);
            }
        },
        Math::Prime { base, span } => {
            emit(base, out, style);
            out.push("'", span);
        }
        Math::Scripts { base, scripts, .. } => {
            emit_term(base, out, style, scripts[0].marker.text().chars().next());
            for (script, grouped) in script_groups(scripts, next, style) {
                out.copy(&script.marker);
                emit_operand(&script.value, grouped, None, out, style);
            }
        }
        Math::Bare(name) => out.push(&name.resolved().typst, &name.span),
        Math::Use { name, .. } => {
            let grouped = super::notation::group_reference(next);
            out.push(if grouped { "#(" } else { "#" }, &name.span);
            out.push(&name.resolved().typst, &name.span);
            if grouped {
                out.push(")", &name.span);
            }
        }
        Math::Unary {
            function,
            span,
            argument,
        } => {
            out.push(function.name(), span);
            out.push("(", span);
            emit(argument, out, style);
            out.push(")", span);
        }
        Math::Quoted {
            operator,
            span,
            text,
        } => {
            out.push(if *operator { "op(\"" } else { "\"" }, span);
            out.copy(text);
            out.push(if *operator { "\")" } else { "\"" }, span);
        }
        Math::Break(span) => out.push(r"\", span),
        Math::Grid { span, cases, parts } => {
            if *cases {
                out.push("cases(", span);
            }
            for (part, next) in siblings(parts, style) {
                if *cases && matches!(part, Math::Break(_)) {
                    out.push(",", part.span());
                } else {
                    emit_term(part, out, style, next);
                }
            }
            if *cases {
                out.push(")", span);
            }
        }
        Math::Sequence { parts, .. } => {
            for (part, next) in siblings(parts, style) {
                emit_term(part, out, style, next);
            }
        }
    }
}

/// Add only the parentheses required by the enclosing math construct.
fn emit_operand(
    value: &Math,
    grouped: bool,
    next: Option<char>,
    out: &mut Emission,
    style: TypstFractionStyle,
) {
    if grouped {
        out.push("(", value.span());
    }
    emit_term(value, out, style, if grouped { None } else { next });
    if grouped {
        out.push(")", value.span());
    }
}
