//! Declaration and label identity within one editable fragment.

mod math;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use typtwin_model::{
    Binding, Diagnostic, Kind, Markup, Name, Related, Span, Value, reserved_latex,
};

/// Reject duplicate heading labels at the second key. Forward and
/// external targets do not need to be present in a standalone buffer.
pub fn check_labels(body: &Markup) -> Result<(), Diagnostic> {
    let mut seen = BTreeSet::new();
    for item in &body.0 {
        if let Kind::Heading {
            label: Some(key), ..
        } = &item.kind
            && !seen.insert(key.text())
        {
            return Err(key.error("E_AMBIGUOUS", "duplicate label", "choose a unique label"));
        }
    }
    Ok(())
}

/// Resolve each side independently, starting with an empty document scope.
pub fn resolve(body: &mut Markup) -> Result<(), Diagnostic> {
    Scope::default().resolve(body)
}

/// A fragment has one ordered scope. Nested markup can use earlier values.
#[derive(Default)]
struct Scope {
    /// Authored spelling maps to a unique declaration.
    values: BTreeMap<String, Declaration>,
}

/// Keep the declaration site alongside its identity for related diagnostics.
struct Declaration {
    /// Shared by all uses, independent of the initializer.
    binding: Arc<Binding>,
    /// Source of the declared name.
    span: Span,
}

impl Scope {
    /// A name becomes visible only after checking its initializer.
    fn resolve(&mut self, body: &mut Markup) -> Result<(), Diagnostic> {
        for item in &mut body.0 {
            match &mut item.kind {
                Kind::Styled(_, inner) | Kind::Heading { title: inner, .. } => {
                    self.resolve(inner)?
                }
                Kind::List(_, entries) => {
                    for entry in entries {
                        self.resolve(&mut entry.body)?;
                    }
                }
                Kind::Define { name, value } => {
                    let Value::Content(content) = value;
                    self.resolve(content)?;
                    self.declare(name)?;
                }
                Kind::Use(name) => self.reference(name)?,
                Kind::Image { .. } => self.require_builtin("image", &item.span)?,
                Kind::Equation { body, .. } => self.math(body)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Both a duplicate and a shadowed built-in need the original site.
    fn collision(at: &Span, previous: &Declaration) -> Diagnostic {
        let mut error = at.error(
            "E_NAME_COLLISION",
            "name already bound in this scope",
            "choose a distinct name",
        );
        error.related = Some(Box::new(Related {
            span: previous.span.clone(),
            path: None,
        }));
        error
    }

    /// Check at use time so a declaration may refer to an earlier built-in.
    fn require_builtin(&self, name: &str, at: &Span) -> Result<(), Diagnostic> {
        if let Some(previous) = self.values.get(name) {
            return Err(Self::collision(at, previous));
        }
        Ok(())
    }

    /// Accept plain, non-reserved names shared by the two grammars.
    fn declare(&mut self, name: &mut Name) -> Result<(), Diagnostic> {
        let spelling = name.span.text();
        if spelling.len() < 2
            || !spelling.bytes().all(|b| b.is_ascii_alphabetic())
            || spelling.starts_with("Tsf")
            || reserved_latex(spelling)
        {
            return Err(name.span.error(
                "E_NAME",
                "invalid declaration name",
                "use a distinct alphabetic control word",
            ));
        }
        self.require_builtin(spelling, &name.span)?;
        let binding = Arc::new(Binding {
            typst: spelling.into(),
            latex: spelling.into(),
        });
        self.values.insert(
            spelling.into(),
            Declaration {
                binding: binding.clone(),
                span: name.span.clone(),
            },
        );
        name.binding = Some(binding);
        Ok(())
    }

    /// Only earlier declarations can supply a prose use.
    fn reference(&self, name: &mut Name) -> Result<(), Diagnostic> {
        let Some(decl) = self.values.get(name.span.text()) else {
            return Err(name.span.error(
                "E_UNRESOLVED",
                "undeclared value",
                "declare the name before using it",
            ));
        };
        name.binding = Some(decl.binding.clone());
        Ok(())
    }
}
