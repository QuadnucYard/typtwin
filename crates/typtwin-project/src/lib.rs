//! Logical project selection. Physical paths and filesystem checks belong to the CLI.

mod registrations;
mod selection;
#[cfg(test)]
mod tests;

use std::{collections::BTreeSet, ops::Range};

use registrations::{citations, floats, functions, templates};
pub use selection::Pair;
use selection::{overlaps, pairs, portable};
use toml_edit::{Document, Table};
use typtwin_model::{
    Diagnostic, FloatTarget, Fragment, Kind, Language, MathFunction, Span, Template,
    TranslationOptions, TypstFractionStyle,
};

/// A validated selection with one pair per managed stem, in manifest order.
#[derive(Debug)]
pub struct Manifest {
    /// Directory relative to the manifest for Typst sources.
    typst_root: String,
    /// Directory relative to the manifest for LaTeX sources.
    latex_root: String,
    /// Translation settings shared by every selected file and its readback.
    pub options: TranslationOptions,
    /// Unambiguous external math calls visible in every selected file.
    pub functions: Vec<MathFunction>,
    /// Declarations supplied at the template boundary.
    pub templates: Vec<Template>,
    /// Paths to unmanaged figures and tables.
    pub floats: Vec<FloatTarget>,
    /// Externally maintained bibliography identities, independent of labels.
    pub citations: BTreeSet<String>,
    /// Selected files, never inferred from surrounding documents.
    pub files: Vec<Pair>,
}

impl Manifest {
    /// Read version 1 and reject unknown options at their keys. All locations
    /// belong to the original TOML, including quoted or escaped strings.
    pub fn parse(text: &str) -> Result<Self, Diagnostic> {
        let source = Span::new(text);
        let locate = |range: Option<Range<usize>>| {
            range
                .and_then(|r| source.slice(r))
                .unwrap_or_else(|| source.at(text.len()))
        };
        let doc = Document::parse(text).map_err(|e| {
            let mut at = locate(e.span());
            // An unfinished header points one byte past its opener. Only
            // back up if the prefix was complete, since an array or a
            // multiline string can also end in a lone opening bracket.
            if at.range().start == text.len()
                && let Some(prefix) = text.strip_suffix('[')
                && Document::parse(prefix).is_ok()
            {
                at = source.at(prefix.len());
            }
            invalid(&at, "invalid TOML")
        })?;
        let table = doc.as_table();
        for (key, _) in table {
            if !matches!(
                key,
                "version"
                    | "typst_root"
                    | "latex_root"
                    | "definitions"
                    | "fragments"
                    | "latex_compat"
                    | "citation_keys"
                    | "float"
                    | "template"
                    | "math_function"
                    | "typst_fraction_style"
            ) {
                let at = locate(table.key(key).and_then(|key| key.span()));
                return Err(invalid(&at, "unsupported manifest setting"));
            }
        }
        let field = |key| {
            table
                .get(key)
                .ok_or_else(|| invalid(&locate(None), "missing required manifest setting"))
        };
        let version = field("version")?;
        if version.as_integer() != Some(1) {
            return Err(invalid(
                &locate(version.span()),
                "expected manifest version 1",
            ));
        }
        let options = options(table, locate)?;
        let path = |key| {
            let item = field(key)?;
            item.as_str()
                .filter(|s| portable(s))
                .ok_or_else(|| invalid(&locate(item.span()), "invalid relative root"))
        };
        let typst_root = path("typst_root")?;
        let latex_root = path("latex_root")?;
        if overlaps(typst_root, latex_root) {
            return Err(invalid(
                &locate(field("latex_root")?.span()),
                "project roots overlap",
            ));
        }
        let definitions = field("definitions")?;
        let definitions = definitions
            .as_array()
            .filter(|a| a.len() <= 1)
            .ok_or_else(|| {
                invalid(
                    &locate(definitions.span()),
                    "expected at most one definitions file",
                )
            })?;
        let fragments = field("fragments")?;
        let entries = fragments
            .as_array()
            .filter(|a| !a.is_empty())
            .ok_or_else(|| {
                invalid(
                    &locate(fragments.span()),
                    "expected a nonempty fragments list",
                )
            })?;
        let files = pairs(definitions, entries, locate)?;
        let citations = citations(table.get("citation_keys"), locate)?;
        let functions = functions(table.get("math_function"), locate)?;
        let templates = templates(table.get("template"), locate, &functions)?;
        if !templates.is_empty() && definitions.is_empty() {
            return Err(invalid(
                &locate(table["template"].span()),
                "template declarations require a definitions file",
            ));
        }
        Ok(Self {
            options,
            functions,
            templates,
            floats: floats(table.get("float"), locate, typst_root, &files)?,
            citations,
            typst_root: typst_root.into(),
            latex_root: latex_root.into(),
            files,
        })
    }

    /// Return the validated directory relative to the selected manifest.
    pub fn root(&self, language: Language) -> &str {
        match language {
            Language::Typst => &self.typst_root,
            Language::Latex => &self.latex_root,
        }
    }
}

/// Read the spelling options once for every document in the selection.
fn options(
    table: &Table,
    locate: impl Fn(Option<Range<usize>>) -> Span,
) -> Result<TranslationOptions, Diagnostic> {
    let mut options = TranslationOptions::default();
    if let Some(item) = table.get("latex_compat") {
        options.latex_compat = item
            .as_bool()
            .ok_or_else(|| invalid(&locate(item.span()), "expected a boolean for latex_compat"))?;
    }
    if let Some(item) = table.get("typst_fraction_style") {
        options.typst_fraction_style = match item.as_str() {
            Some("auto") => TypstFractionStyle::Auto,
            Some("frac") => TypstFractionStyle::Frac,
            Some("slash") => TypstFractionStyle::Slash,
            _ => {
                return Err(invalid(
                    &locate(item.span()),
                    "expected typst_fraction_style to be auto, frac or slash",
                ));
            }
        };
    }
    Ok(options)
}

/// Shared modules may export declarations, never document content.
pub fn validate_definitions(fragment: &Fragment) -> Result<(), Diagnostic> {
    for item in &fragment.body.0 {
        match &item.kind {
            Kind::Template(_) | Kind::Define { .. } | Kind::Comment(_) | Kind::Block(_) => {}
            Kind::Text if item.span.text().trim().is_empty() => {}
            _ => {
                return Err(item.span.error(
                    "E_UNSUPPORTED",
                    "content in a definitions file",
                    "move document content to a fragment",
                ));
            }
        }
    }
    Ok(())
}

/// Keep configuration errors distinct from failures in selected source text.
fn invalid(at: &Span, message: &'static str) -> Diagnostic {
    at.error(
        "E_CONFIG",
        message,
        "check version, relative roots and selected stems",
    )
}
