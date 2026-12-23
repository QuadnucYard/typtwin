//! Emit notation from verified term boundaries.

use typtwin_model::{Emission, Math};

/// Emit a complete term without consuming adjacent items.
pub(crate) fn emit(body: &Math, out: &mut Emission) {
    match body {
        Math::Literal(span) if span.text() == "%" => out.push(r"\%", span),
        Math::Literal(span) => out.copy(span),
        Math::Symbol { symbol, span } => {
            out.push(r"\", span);
            out.push(symbol.latex, span);
        }
        Math::Sequence { parts, .. } => {
            for part in parts {
                emit(part, out);
            }
        }
    }
}
