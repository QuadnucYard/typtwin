//! Label identity within one editable fragment.

use std::collections::BTreeSet;

use typtwin_model::{Diagnostic, Kind, Markup};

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
