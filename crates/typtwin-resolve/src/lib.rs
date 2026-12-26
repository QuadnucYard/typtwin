//! Declaration identity and reversible names, independent of either parser.

mod math;
mod names;
mod references;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use names::binding;
use typtwin_model::{
    Binding, Diagnostic, Kind, Language, Markup, Name, Related, Rules, Span, Value,
};

/// Naming policy and identity of the file being analyzed.
#[derive(Clone, Copy)]
pub enum Module<'a> {
    /// A single independent buffer uses the global spelling.
    Standalone,
    /// A configured definitions file exports its names to later inputs.
    Shared(&'a str),
    /// Content declarations are qualified by the current file.
    Local(&'a str),
}

/// Visible declarations keyed by the spelling in the language being read.
#[derive(Clone, Default)]
pub struct Scope {
    /// Decoded Typst names whose LaTeX spelling differs. Share the binding
    /// so section scopes need no extra copy of the qualified command.
    aliases: BTreeMap<String, Arc<Binding>>,
    /// Names visible at this point in declaration order.
    values: BTreeMap<String, Declaration>,
    /// Template guards encountered so far.
    templates: BTreeSet<String>,
}

/// Keep lookup independent of the value, including for imported names.
#[derive(Clone)]
struct Declaration {
    /// Stable identity shared with every resolved use.
    binding: Arc<Binding>,
    /// Original declaration for collision reports.
    span: Span,
    /// Context a use must match.
    mode: Mode,
}

impl Declaration {
    /// Locate the earlier binding, including its file for an imported name.
    fn related(&self, at: &Span, language: Language) -> Box<Related> {
        let path = (!self.span.same_source(at)).then(|| {
            let extension = match language {
                Language::Typst => "typ",
                Language::Latex => "tex",
            };
            format!("{}.{extension}", self.binding.module)
        });
        Box::new(Related {
            span: self.span.clone(),
            path,
        })
    }
}

/// A content macro and a math value have different use syntax.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    /// Inline document content.
    Content,
    /// Named notation with a math body and a prose wrapper.
    Formula,
    /// A formula operand.
    Math,
}

impl Scope {
    /// Test visibility of a previously checked external declaration.
    pub fn has_template(&self, name: &str) -> bool {
        self.templates.contains(name)
    }

    /// Resolve in order, qualifying configured locals by their file stem.
    /// Stop at the first collision or use without an earlier declaration.
    pub fn resolve(
        &mut self,
        body: &mut Markup,
        language: Language,
        module: Module<'_>,
        rules: Rules<'_>,
    ) -> Result<(), Diagnostic> {
        let mut labels = BTreeSet::new();
        for item in &mut body.0 {
            match &mut item.kind {
                Kind::Styled(_, title) => self.resolve(title, language, module, rules)?,
                Kind::Heading { title, label, .. } => {
                    if let Some(key) = label {
                        references::label(&mut labels, key, rules)?;
                    }
                    self.resolve(title, language, module, rules)?
                }
                Kind::Reference { key, citation } => {
                    *citation = Some(references::classify(key, *citation, rules)?);
                }
                Kind::Image { .. } => self.require_builtin("image", &item.span, language)?,
                Kind::Float(float) => {
                    references::label(&mut labels, &float.label, rules)?;
                    self.require_builtin("figure", &item.span, language)?;
                    self.require_builtin("top", &item.span, language)?;
                    // Only a written kind evaluates a name in the section scope.
                    if float.target.explicit_kind {
                        let kind = if float.target.table { "table" } else { "image" };
                        self.require_builtin(kind, &item.span, language)?;
                    }
                    self.resolve(&mut float.caption, language, module, rules)?;
                }
                Kind::List(_, items) => {
                    for item in items {
                        self.resolve(&mut item.body, language, module, rules)?;
                    }
                }
                Kind::Template(template) => {
                    if !matches!(module, Module::Shared(_))
                        || !self.templates.insert(template.name.clone())
                    {
                        return Err(item.span.error(
                            "E_TEMPLATE",
                            "duplicate or misplaced template declaration",
                            "declare each helper once in shared definitions",
                        ));
                    }
                }
                Kind::TextCall(template, _) => {
                    if !self.has_template(&template.name) {
                        return Err(item.span.unsupported());
                    }
                }
                Kind::Use(name) => self.reference(name, Mode::Content)?,
                Kind::Define { name, value } => {
                    let mode = match value {
                        Value::Formula(formula) | Value::Applied(formula) => {
                            self.math(formula, language, rules)?;
                            Mode::Formula
                        }
                        Value::Integer(_) => Mode::Math,
                        Value::Content(body) => {
                            // Never let an initializer resolve against itself.
                            self.resolve(body, language, module, rules)?;
                            Mode::Content
                        }
                    };
                    self.declare(name, mode, language, module, rules)?;
                }
                Kind::Equation { body, .. } => self.math(body, language, rules)?,
                Kind::Linebreak
                | Kind::Omitted
                | Kind::Code(_)
                | Kind::Text
                | Kind::NonbreakingSpace
                | Kind::Percent
                | Kind::Comment(_)
                | Kind::Block(_) => {}
            }
        }
        Ok(())
    }

    /// Look through encoded LaTeX names to the binding visible in Typst.
    fn typst_declaration(&self, name: &str) -> Option<&Declaration> {
        let spelling = self
            .aliases
            .get(name)
            .map_or(name, |binding| binding.latex.as_str());
        // A literal Typst name such as `TsfGGL` can coincide with the
        // encoded LaTeX spelling of a different name (`k`).
        self.values
            .get(spelling)
            .filter(|decl| decl.binding.typst == name)
    }

    /// Check at the use site so an initializer can still use the earlier
    /// meaning of a name and explicit references can use the new one.
    fn require_builtin(&self, name: &str, at: &Span, language: Language) -> Result<(), Diagnostic> {
        if let Some(previous) = self.typst_declaration(name) {
            let mut error = at.error(
                "E_NAME_COLLISION",
                "a value shadows a built-in Typst name",
                "rename the value before using the built-in",
            );
            error.related = Some(previous.related(at, language));
            return Err(error);
        }
        Ok(())
    }

    /// Register one checked initializer, rejecting collisions in either spelling.
    fn declare(
        &mut self,
        name: &mut Name,
        mode: Mode,
        language: Language,
        module: Module<'_>,
        rules: Rules<'_>,
    ) -> Result<(), Diagnostic> {
        let local = match module {
            Module::Local(stem) => Some(stem),
            _ => None,
        };
        let spelling = name.span.text();
        let mut binding = binding(language, spelling, local, rules.options).ok_or_else(|| {
            name.span.error(
                "E_NAME",
                match mode {
                    Mode::Content => "invalid or noncanonical content name",
                    Mode::Formula | Mode::Math => "invalid or noncanonical math name",
                },
                "use a reversible identifier",
            )
        })?;
        if mode == Mode::Formula
            && (binding.typst.len() < 2 || !binding.typst.bytes().all(|c| c.is_ascii_alphabetic()))
        {
            return Err(name.span.unsupported());
        }
        if rules
            .templates
            .iter()
            .any(|t| t.name == binding.typst || t.latex == binding.latex)
            || rules
                .functions
                .iter()
                .any(|f| f.typst == binding.typst || f.latex == binding.latex)
        {
            return Err(name.span.error(
                "E_NAME_COLLISION",
                "declaration conflicts with a template function",
                "choose a distinct value or template name",
            ));
        }
        if let Module::Shared(stem) = module {
            binding.module = stem.into();
        }
        // A qualified local LaTeX command can still shadow a
        // shared name once decoded back to Typst.
        if let Some(previous) = self
            .values
            .get(spelling)
            .or_else(|| self.typst_declaration(&binding.typst))
        {
            let mut error = name.span.error(
                "E_NAME_COLLISION",
                "name already bound in this scope",
                "choose a distinct name",
            );
            error.related = Some(previous.related(&name.span, language));
            return Err(error);
        }
        let symbol = Arc::new(binding);
        // Only decoded commands require a second key. Publish both keys
        // together after checking the initializer and both spellings.
        if symbol.typst != spelling {
            self.aliases.insert(symbol.typst.clone(), symbol.clone());
        }
        self.values.insert(
            spelling.into(),
            Declaration {
                binding: symbol.clone(),
                span: name.span.clone(),
                mode,
            },
        );
        name.binding = Some(symbol);
        Ok(())
    }

    /// Resolve a use without substituting the declaration's body.
    fn reference(&self, name: &mut Name, mode: Mode) -> Result<(), Diagnostic> {
        let Some(decl) = self.values.get(name.span.text()) else {
            return Err(name.span.error(
                "E_UNRESOLVED",
                match mode {
                    Mode::Content => "undeclared content value",
                    Mode::Formula | Mode::Math => "undeclared math value",
                },
                "declare the name before using it",
            ));
        };
        if decl.mode != mode && !(mode == Mode::Content && decl.mode == Mode::Formula) {
            return Err(name.span.error(
                "E_MODE",
                "value used outside its declared mode",
                "use content names in prose and math names in formulas",
            ));
        }
        name.binding = Some(decl.binding.clone());
        Ok(())
    }
}
