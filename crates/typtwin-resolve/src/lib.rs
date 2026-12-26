//! Declaration and label identity within one editable fragment.

mod math;
mod names;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use typtwin_model::{Binding, Diagnostic, Kind, Language, Markup, Name, Related, Span, Value};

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
pub fn resolve(
    body: &mut Markup,
    language: Language,
    latex_compat: bool,
) -> Result<(), Diagnostic> {
    Scope {
        latex_compat,
        language,
        values: BTreeMap::new(),
    }
    .resolve(body)
}

/// A fragment has one ordered scope. Nested markup can use earlier values.
struct Scope {
    /// Reserve names used for optional LaTeX delimiter commands.
    latex_compat: bool,
    /// Language of the declarations and references being checked.
    language: Language,
    /// Index by Typst name so an encoded command still shadows the built-in.
    values: BTreeMap<String, Declaration>,
}

/// Keep the declaration site alongside its identity for related diagnostics.
struct Declaration {
    /// Determines whether a use needs math or prose syntax.
    mode: Mode,
    /// Shared by all uses, independent of the initializer.
    binding: Arc<Binding>,
    /// Source of the declared name.
    span: Span,
}

/// A name has a fixed use syntax regardless of the text of its value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Inline prose use.
    Content,
    /// Named notation, also available in prose.
    Formula,
    /// Explicit integer inside math.
    Math,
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
                    let mode = match value {
                        Value::Content(content) => {
                            self.resolve(content)?;
                            Mode::Content
                        }
                        Value::Formula(formula) => {
                            self.math(formula)?;
                            Mode::Formula
                        }
                        Value::Integer(_) => Mode::Math,
                    };
                    self.declare(name, mode)?;
                }
                Kind::Use(name) => self.reference(name, Mode::Content)?,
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

    /// Decode the canonical spelling before checking for a duplicate.
    fn declare(&mut self, name: &mut Name, mode: Mode) -> Result<(), Diagnostic> {
        let binding = names::binding(self.language, name.span.text(), self.latex_compat)
            .ok_or_else(|| {
                name.span.error(
                    "E_NAME",
                    "invalid or noncanonical declaration name",
                    "use a reversible name",
                )
            })?;
        // A lone letter is always a literal. Digits and hyphens split
        // bare math identifiers into separate terms.
        if mode == Mode::Formula
            && (binding.typst.len() < 2 || !binding.typst.bytes().all(|c| c.is_ascii_alphabetic()))
        {
            return Err(name.span.unsupported());
        }
        self.require_builtin(&binding.typst, &name.span)?;
        let binding = Arc::new(binding);
        self.values.insert(
            binding.typst.clone(),
            Declaration {
                mode,
                binding: binding.clone(),
                span: name.span.clone(),
            },
        );
        name.binding = Some(binding);
        Ok(())
    }

    /// Only earlier declarations in the expected mode can supply a use.
    fn reference(&self, name: &mut Name, mode: Mode) -> Result<(), Diagnostic> {
        let identity = names::binding(self.language, name.span.text(), self.latex_compat);
        let Some(decl) = identity.and_then(|b| self.values.get(&b.typst)) else {
            return Err(name.span.error(
                "E_UNRESOLVED",
                "undeclared value",
                "declare the name before using it",
            ));
        };
        if decl.mode != mode && !(mode == Mode::Content && decl.mode == Mode::Formula) {
            return Err(name.span.error(
                "E_MODE",
                "value used outside its declared mode",
                "use content in prose and integers inside equations",
            ));
        }
        name.binding = Some(decl.binding.clone());
        Ok(())
    }
}
