//! Resolve math operands against declarations visible at the enclosing equation.

use typtwin_model::{Diagnostic, Language, Math, Name};

use crate::{Mode, Scope};

impl Scope {
    /// Look up each explicit use in the scope at its enclosing equation.
    /// Arguments cannot declare or shadow bindings.
    pub(super) fn math(&self, body: &mut Math, language: Language) -> Result<(), Diagnostic> {
        match body {
            Math::Quoted {
                operator: true,
                span,
                ..
            } => self.require_builtin("op", span, language)?,
            Math::Quoted { .. } | Math::Literal(_) => {}
            Math::Symbol { symbol, span } => {
                // A shared wrapper may deliberately rebind the built-in
                // in terms of its earlier meaning. TeX uses the encoded
                // declaration name, leaving the original command distinct.
                if language == Language::Typst
                    && self
                        .values
                        .get(span.text())
                        .is_some_and(|d| d.mode == Mode::Formula)
                {
                    *body = Math::Bare(Name::new(span.clone()));
                    return self.math(body, language);
                }
                let root = symbol.typst.split('.').next().expect("symbol root");
                self.require_builtin(root, span, language)?;
            }
            Math::Delimited { head, body, .. } => {
                if let Some(head) = head {
                    self.math(head, language)?;
                }
                self.math(body, language)?;
            }
            Math::Prime { base, .. } => self.math(base, language)?,
            Math::Scripts { base, scripts, .. } => {
                self.math(base, language)?;
                for script in scripts {
                    self.math(&mut script.value, language)?;
                }
            }
            Math::Bare(name) => {
                if !self.values.contains_key(name.span.text()) {
                    return Err(name.span.unsupported());
                }
                self.reference(name, Mode::Formula)?;
            }
            Math::Use { name, .. } => {
                if language == Language::Latex
                    && self
                        .values
                        .get(name.span.text())
                        .is_some_and(|d| d.mode == Mode::Formula)
                {
                    *body = Math::Bare(Name::new(name.span.clone()));
                    return self.math(body, language);
                }
                self.reference(name, Mode::Math)?;
            }
            Math::Break(_) => {}
            Math::Grid { cases, span, parts } => {
                if *cases {
                    self.require_builtin("cases", span, language)?;
                }
                for part in parts {
                    self.math(part, language)?;
                }
            }
            Math::Call {
                arguments: parts, ..
            }
            | Math::Sequence { parts, .. } => {
                for part in parts {
                    self.math(part, language)?;
                }
            }
            Math::Unary {
                span,
                function,
                argument,
            } => {
                self.require_builtin(function.name(), span, language)?;
                self.math(argument, language)?;
            }
            Math::Fraction(frac) => {
                self.math(&mut frac.numerator, language)?;
                self.math(&mut frac.denominator, language)?;
            }
        }
        Ok(())
    }
}
