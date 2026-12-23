//! Isolate parse failures and verify retained bytes independently.

use crate::{
    Language::{Latex, Typst},
    compare, latex, translate_fragment, typst,
};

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

#[test]
fn forced_breaks_are_distinct_from_line_endings() {
    for (from, src, out) in [
        (Typst, "A\\ \nB", "A\\\\ \nB"),
        (Latex, "A\\\\ \nB", "A\\ \nB"),
    ] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    assert!(translate_fragment(Latex, r"A\\[1pt] B").is_err());
}

#[test]
fn comment_payloads_are_opaque() {
    for (from, src, out) in [
        (Typst, "// #for\nBody", "% #for\nBody"),
        (Latex, "% #for\nBody", "// #for\nBody"),
    ] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    assert!(translate_fragment(Typst, "Body // hidden").is_err());
}
#[test]
fn nonbreaking_spaces_keep_their_neighbors() {
    for from in [Typst, Latex] {
        let src = "A~B x~42";
        assert_eq!(translate_fragment(from, src).unwrap().text(), src);
        assert_eq!(
            translate_fragment(from, "a~&").unwrap_err()[0]
                .primary
                .text(),
            "&"
        );
    }
}
