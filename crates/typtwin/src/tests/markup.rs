//! Isolate parse failures and verify retained bytes independently.

use crate::{Language::Typst, compare, latex, translate_fragment, typst};

#[test]
fn changing_a_single_gap_fails_verification() {
    let original = typst::read("π\r\n\nText").unwrap();
    let changed = latex::read("π\n\nText").unwrap();
    assert_eq!(compare(&original, &changed).unwrap_err().code, "E_CHANGED");
}

#[test]
fn an_unsupported_statement_never_returns_the_prefix() {
    let error = &translate_fragment(Typst, "π\n#for i in (1, 2) [Hello]").unwrap_err()[0];
    assert_eq!(error.code, "E_UNSUPPORTED");
    assert_eq!(error.primary.text(), "#for");
}
