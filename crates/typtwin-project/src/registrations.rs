//! Validate external identifiers without opening their targets.

use std::{collections::BTreeSet, ops::Range};

use toml_edit::{Item as TomlItem, Table};
use typtwin_model::{Diagnostic, Language, MathFunction, Span, Symbol, Unary, reserved_latex};

use crate::invalid;

/// Cover the declaration from its header through its last written value.
/// TOML table spans cover just the header. Use the parsed values to include
/// dotted fields without consuming trailing comments or a subsequent table.
fn declaration(table: &Table) -> Option<Range<usize>> {
    let mut range = table.span()?;
    for (_, value) in table.get_values() {
        if let Some(field) = value.span() {
            range.end = range.end.max(field.end);
        }
    }
    Some(range)
}

/// Keep configured bibliography keys unique and valid in both languages.
pub(super) fn citations(
    item: Option<&TomlItem>,
    locate: impl Fn(Option<Range<usize>>) -> Span,
) -> Result<BTreeSet<String>, Diagnostic> {
    let mut citations = BTreeSet::new();
    if let Some(keys) = item {
        for value in keys
            .as_array()
            .ok_or_else(|| invalid(&locate(keys.span()), "expected citation keys"))?
        {
            let key = value
                .as_str()
                .ok_or_else(|| invalid(&locate(value.span()), "expected a citation key"))?;
            if Span::new(key).check_key().is_err() || !citations.insert(key.to_owned()) {
                return Err(invalid(
                    &locate(value.span()),
                    "invalid or duplicate citation key",
                ));
            }
        }
    }
    Ok(citations)
}

/// A template or external signature must not replace a name that the
/// readers interpret as a built-in call, symbol or explicit float kind.
fn reserved_typst(name: &str) -> bool {
    matches!(name, "op" | "frac" | "cases" | "figure" | "image" | "table")
        || Unary::named(name).is_some()
        || Symbol::named(Language::Typst, name).is_some()
}

/// Require one inverse per command and one command per name and arity.
/// Separate commands let a template overload a Typst name without guessing
/// how many groups the LaTeX reader should consume.
pub(super) fn functions(
    item: Option<&TomlItem>,
    locate: impl Fn(Option<Range<usize>>) -> Span,
) -> Result<Vec<MathFunction>, Diagnostic> {
    let Some(item) = item else {
        return Ok(Vec::new());
    };
    let tables = item
        .as_array_of_tables()
        .ok_or_else(|| invalid(&locate(item.span()), "expected math_function tables"))?;
    let mut functions = Vec::<MathFunction>::new();
    for table in tables {
        for (key, _) in table {
            if !matches!(key, "typst" | "latex" | "arity") {
                return Err(invalid(
                    &locate(table.key(key).and_then(|k| k.span())),
                    "unknown math function setting",
                ));
            }
        }
        let field = |key: &str| {
            table
                .get(key)
                .ok_or_else(|| invalid(&locate(declaration(table)), "incomplete math function"))
        };
        let name = |key| {
            let item = field(key)?;
            let word = item
                .as_str()
                .filter(|s| s.len() >= 2 && s.bytes().all(|b| b.is_ascii_alphabetic()));
            word.ok_or_else(|| invalid(&locate(item.span()), "expected a multi-letter ASCII name"))
        };
        let typst = name("typst")?;
        let latex = name("latex")?;
        let count = field("arity")?;
        let arity = match count.as_integer() {
            Some(1) => 1,
            Some(2) => 2,
            Some(3) => 3,
            _ => {
                return Err(invalid(
                    &locate(count.span()),
                    "expected one to three math arguments",
                ));
            }
        };
        if reserved_typst(typst)
            || functions
                .iter()
                .any(|f| f.typst == typst && f.arity == arity)
        {
            return Err(invalid(
                &locate(field("typst")?.span()),
                "ambiguous Typst math function",
            ));
        }
        if latex.starts_with("Tsf")
            || latex == "frac"
            || reserved_latex(latex)
            || Unary::named(latex).is_some()
            || functions.iter().any(|f| f.latex == latex)
        {
            return Err(invalid(
                &locate(field("latex")?.span()),
                "ambiguous LaTeX math command",
            ));
        }
        functions.push(MathFunction {
            typst: typst.into(),
            latex: latex.into(),
            arity,
        });
    }
    Ok(functions)
}
