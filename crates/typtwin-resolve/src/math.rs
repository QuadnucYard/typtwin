//! Resolve math operands against declarations visible at the enclosing equation.

use typtwin_model::{Diagnostic, Language, Math, Name};

use crate::{Mode, Scope};

impl Scope {
    /// Look up each explicit use in the scope at its enclosing equation.
    /// Arguments cannot declare or shadow bindings.
    pub(super) fn math(&self, body: &mut Math) -> Result<(), Diagnostic> {
        match body {
            Math::Quoted {
                operator: true,
                span,
                ..
            } => self.require_builtin("op", span)?,
            Math::Quoted { .. } | Math::Literal(_) => {}
            Math::Symbol { symbol, span } => {
                // A formula initializer sees the original symbol. Later
                // uses of its Typst spelling refer to the declaration.
                if self.language == Language::Typst
                    && self
                        .values
                        .get(span.text())
                        .is_some_and(|d| d.mode == Mode::Formula)
                {
                    *body = Math::Bare(Name::new(span.clone()));
                    return self.math(body);
                }
                let root = symbol.typst.split('.').next().expect("symbol root");
                self.require_builtin(root, span)?;
            }
            Math::Delimited { head, body, .. } => {
                if let Some(head) = head {
                    self.math(head)?;
                }
                self.math(body)?;
            }
            Math::Prime { base, .. } => self.math(base)?,
            Math::Scripts { base, scripts, .. } => {
                self.math(base)?;
                for script in scripts {
                    self.math(&mut script.value)?;
                }
            }
            Math::Bare(name) => {
                if !self.values.contains_key(name.span.text()) {
                    return Err(name.span.unsupported());
                }
                self.reference(name, Mode::Formula)?;
            }
            Math::Use { name, .. } => {
                // The same TeX command syntax can denote either value.
                // Consult the declaration before choosing Typst notation.
                if self.language == Language::Latex
                    && super::names::binding(self.language, name.span.text(), self.latex_compat)
                        .and_then(|b| self.values.get(&b.typst))
                        .is_some_and(|d| d.mode == Mode::Formula)
                {
                    self.reference(name, Mode::Formula)?;
                    *body = Math::Bare(Name {
                        span: name.span.clone(),
                        binding: name.binding.take(),
                    });
                } else {
                    self.reference(name, Mode::Math)?;
                }
            }
            Math::Break(_) => {}
            Math::Grid { cases, span, parts } => {
                if *cases {
                    self.require_builtin("cases", span)?;
                }
                for part in parts {
                    self.math(part)?;
                }
            }
            Math::Sequence { parts, .. } => {
                for part in parts {
                    self.math(part)?;
                }
            }
            Math::Unary {
                span,
                function,
                argument,
            } => {
                self.require_builtin(function.name(), span)?;
                self.math(argument)?;
            }
            Math::Fraction(frac) => {
                self.math(&mut frac.numerator)?;
                self.math(&mut frac.denominator)?;
            }
        }
        Ok(())
    }
}
