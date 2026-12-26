//! Comment payloads, placement and recovery of complete blocks.

use crate::{Language, compare, latex, translate_fragment, typst};

#[test]
fn standalone_comments_keep_payloads_and_physical_lines() {
    let typ = "π\r\n  // #show $ %  \n \t\r\n\r//\n//!note\r\n//|final";
    let tex = "π\r\n  % #show $ %  \n \t\r\n\r%\n%!!note\r\n%!|final";
    for (from, input, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text(), expected);
        assert!(output.warnings().is_empty());
    }
    let original = typst::read("// first\n// second").unwrap();
    let swapped = latex::read("% second\n% first").unwrap();
    assert_eq!(
        compare(&original, &swapped).unwrap_err().primary.text(),
        "// first"
    );
}

#[test]
fn block_comments_keep_their_own_lines_and_nested_delimiters() {
    let typ = "π\r\n  /* one\r\n\n/* inner */ \r#show $ %\n*/  \n/* next */\n\n//|last";
    let tex = "π\r\n%|  /* one\r\n%|\n%|/* inner */ \r%|#show $ %\n%|*/  \n%|/* next */\n\n%!|last";
    for (from, input, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text(), expected);
        assert!(output.warnings().is_empty());
    }
    let source = typst::read("/* first\nsecond */").unwrap();
    let altered = latex::read("%|/* first\r\n%|second */").unwrap();
    assert_eq!(compare(&source, &altered).unwrap_err().code, "E_CHANGED");
}

#[test]
fn malformed_blocks_never_restore_active_text() {
    for (from, input) in [
        (Language::Typst, "/*/"),
        (Language::Typst, "/* /* still open */"),
        (Language::Typst, "x /* note */"),
        (Language::Typst, "/* note */ x"),
        (Language::Latex, "%|/* open"),
        (Language::Latex, " %|/* indented marker */"),
        (Language::Latex, "%|/* note */ #show"),
        (Language::Latex, "%|/* note */ /* again */"),
        (Language::Latex, "%|/*\n\n%|*/"),
        (Language::Latex, "%|/*\n% missing marker\n%|*/"),
    ] {
        let errors = translate_fragment(from, input).unwrap_err();
        assert_eq!(errors[0].code, "E_UNSUPPORTED", "{input}");
        assert!(!errors[0].primary.text().is_empty());
    }
}

#[test]
fn unsupported_comment_placement_and_reserved_markers_are_located() {
    for (from, input, anchor) in [
        (Language::Typst, "π // suffix", "// suffix"),
        (Language::Latex, "π % suffix", "% suffix"),
        (Language::Latex, "π\n%|unbalanced", "%|unbalanced"),
        (Language::Latex, "π\n%!invalid", "%!invalid"),
    ] {
        let errors = translate_fragment(from, input).unwrap_err();
        assert_eq!(errors[0].primary.text(), anchor);
    }
}
