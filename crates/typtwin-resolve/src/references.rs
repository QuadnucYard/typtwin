//! Classify literal references from the manifest without opening their targets.

use std::collections::BTreeSet;

use typtwin_model::{Diagnostic, Rules, Span};

/// An exact bibliography match is the only way to select a citation.
/// All other keys can refer to objects in the surrounding document.
fn is_citation(key: &Span, rules: Rules<'_>) -> bool {
    rules
        .citations
        .is_some_and(|keys| keys.contains(key.text()))
}

/// Reject conflicting owners during the ordinary walk of one fragment.
/// Borrow the original text only until that walk finishes.
pub(super) fn label<'a>(
    seen: &mut BTreeSet<&'a str>,
    key: &'a Span,
    rules: Rules<'_>,
) -> Result<(), Diagnostic> {
    if is_citation(key, rules) || !seen.insert(key.text()) {
        return Err(key.error(
            "E_AMBIGUOUS",
            "duplicate or ambiguous label",
            "choose a unique label outside the bibliography",
        ));
    }
    Ok(())
}

/// Check an explicit LaTeX command before its distinction is lost in Typst.
/// Returning through the same manifest must recover the original command.
pub(super) fn classify(
    key: &Span,
    claimed: Option<bool>,
    rules: Rules<'_>,
) -> Result<bool, Diagnostic> {
    let citation = is_citation(key, rules);
    if claimed.is_some_and(|kind| kind != citation) {
        return Err(key.error(
            "E_MODE",
            "reference has the wrong target kind",
            if citation {
                r"use \cite for a registered bibliography key"
            } else {
                r"register the key in citation_keys or use \autoref"
            },
        ));
    }
    Ok(citation)
}
