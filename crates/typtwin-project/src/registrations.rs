//! Validate external identifiers without opening their targets.

use std::{collections::BTreeSet, ops::Range};

use toml_edit::Item as TomlItem;
use typtwin_model::{Diagnostic, Span};

use crate::invalid;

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
