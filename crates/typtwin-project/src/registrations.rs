//! Check external names, signatures and targets without loading their files.

use std::{collections::BTreeSet, ops::Range};

use toml_edit::{Item as TomlItem, Table};
use typtwin_model::{
    Diagnostic, FloatTarget, Language, MathFunction, Span, Symbol, Template, Unary, reserved_latex,
};

use crate::{
    Pair, invalid,
    selection::{SelectedPaths, portable},
};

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

/// Require unique inverses and keep external bodies out of the selected set.
/// A Typst section can name a sibling directory one level up.
pub(super) fn floats(
    item: Option<&TomlItem>,
    locate: impl Fn(Option<Range<usize>>) -> Span,
    typst_root: &str,
    files: &[Pair],
) -> Result<Vec<FloatTarget>, Diagnostic> {
    let Some(item) = item else { return Ok(vec![]) };
    let selected = SelectedPaths::new(typst_root, files);
    let mut targets = Vec::<FloatTarget>::new();
    for table in item
        .as_array_of_tables()
        .ok_or_else(|| invalid(&locate(item.span()), "expected float tables"))?
    {
        let bad = || {
            invalid(
                &locate(declaration(table)),
                "invalid or ambiguous float target",
            )
        };
        if table
            .iter()
            .any(|(k, _)| !matches!(k, "typst" | "latex" | "kind" | "scope" | "explicit_kind"))
        {
            return Err(bad());
        }
        let field = |key| table.get(key).and_then(TomlItem::as_str).ok_or_else(bad);
        let typst = field("typst")?;
        let latex = field("latex")?;
        let kind = field("kind")?;
        let scope = table
            .get("scope")
            .map(|s| {
                s.as_str()
                    .filter(|s| matches!(*s, "column" | "parent"))
                    .ok_or_else(bad)
            })
            .transpose()?;
        let explicit_kind = table
            .get("explicit_kind")
            .map(|s| s.as_bool().ok_or_else(bad))
            .transpose()?
            .unwrap_or(false);
        if !typst
            .strip_prefix("../")
            .unwrap_or(typst)
            .strip_suffix(".typ")
            .is_some_and(portable)
            || !latex.strip_suffix(".tex").is_some_and(portable)
            || !matches!(kind, "table" | "figure")
            || targets
                .iter()
                .any(|f| f.typst.eq_ignore_ascii_case(typst) || f.latex.eq_ignore_ascii_case(latex))
        {
            return Err(bad());
        }
        for (key, conflict) in [
            ("typst", selected.includes_typst(typst)),
            ("latex", selected.includes_latex(latex)),
        ] {
            if conflict {
                return Err(invalid(
                    &locate(table[key].span()),
                    "external float target overlaps a selected file",
                ));
            }
        }
        targets.push(FloatTarget {
            typst: typst.into(),
            latex: latex.into(),
            table: kind == "table",
            explicit_kind,
            scope: scope.map(str::to_owned),
        });
    }
    Ok(targets)
}

/// A template or external signature must not replace a name that the
/// readers interpret as a built-in call, symbol or explicit float kind.
fn reserved_typst(name: &str) -> bool {
    matches!(name, "op" | "frac" | "cases" | "figure" | "image" | "table")
        || Unary::named(name).is_some()
        || Symbol::named(Language::Typst, name).is_some()
}

/// Validate only the signature and uniqueness here. The Typst reader
/// requires the source to match a single complete closure before export.
pub(super) fn templates(
    item: Option<&TomlItem>,
    locate: impl Fn(Option<Range<usize>>) -> Span,
    functions: &[MathFunction],
) -> Result<Vec<Template>, Diagnostic> {
    let Some(item) = item else { return Ok(vec![]) };
    let tables = item
        .as_array_of_tables()
        .ok_or_else(|| invalid(&locate(item.span()), "expected template tables"))?;
    let mut result = Vec::<Template>::new();
    for table in tables {
        let bad = || {
            invalid(
                &locate(declaration(table)),
                "invalid or ambiguous template declaration",
            )
        };
        if table
            .iter()
            .any(|(k, _)| !matches!(k, "source" | "latex" | "text"))
        {
            return Err(bad());
        }
        let field = |key| table.get(key).and_then(TomlItem::as_str).ok_or_else(bad);
        let source = field("source")?;
        let (name, _) = source
            .strip_prefix("#let ")
            .and_then(|s| s.split_once('('))
            .ok_or_else(bad)?;
        let latex = field("latex")?;
        let text = table
            .get("text")
            .map(|i| i.as_bool().ok_or_else(bad))
            .transpose()?
            .unwrap_or(false);
        if !name.starts_with(|c: char| c.is_ascii_alphabetic())
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !latex.bytes().all(|b| b.is_ascii_alphabetic())
            || latex.len() < 2
            || latex.starts_with("Tsf")
            || reserved_latex(latex)
            || reserved_typst(name)
            || result.iter().any(|t| t.name == name || t.latex == latex)
            || functions
                .iter()
                .any(|f| (text && f.typst == name) || (f.latex == latex && f.typst != name))
        {
            return Err(bad());
        }
        result.push(Template {
            source: source.into(),
            name: name.into(),
            latex: latex.into(),
            text,
        });
    }
    Ok(result)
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
