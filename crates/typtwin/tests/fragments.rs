//! Byte-level contract tests using only the public fragment API.

use typtwin::{
    Language::{Latex, Typst},
    Severity, TranslationOptions, UnsupportedPolicy, translate_fragment,
    translate_fragment_with_options,
};

/// Start from both authored inputs, then check return bytes and stability.
fn exact(typst: &str, latex: &str) {
    for (from, to, input, expected) in [(Typst, Latex, typst, latex), (Latex, Typst, latex, typst)]
    {
        let target = translate_fragment(from, input).unwrap();
        assert_eq!(target.text().as_bytes(), expected.as_bytes(), "{input:?}");
        let back = translate_fragment(to, target.text()).unwrap();
        assert_eq!(back.text().as_bytes(), input.as_bytes());
        let again = translate_fragment(from, back.text()).unwrap();
        assert_eq!(again.text().as_bytes(), expected.as_bytes());
        for result in [target, back, again] {
            assert!(result.warnings().is_empty());
        }
    }
}

#[test]
fn preserve_empty_and_mixed_whitespace_inputs() {
    for text in ["", "\t\n\r\n", "Two lines.\nAnd a third?\r\n\r\nYes!"] {
        exact(text, text);
    }
}

#[test]
fn omissions_require_explicit_consent_and_an_exact_span() {
    let options = TranslationOptions {
        unsupported: UnsupportedPolicy::Drop,
        ..TranslationOptions::default()
    };
    for (from, statement) in [
        (Typst, "#for i in (1, 2) [Hello]"),
        (Latex, r"\documentclass{article}"),
    ] {
        let text = format!("π\r\n{statement}\nAfter");
        assert!(translate_fragment(from, &text).is_err());
        let output = translate_fragment_with_options(from, &text, options).unwrap();
        assert_eq!(output.text(), "π\r\n\nAfter");
        let [warning] = output.warnings() else {
            panic!("one warning per omission")
        };
        assert_eq!(warning.severity, Severity::Warning);
        assert_eq!(warning.code, "W_DROPPED");
        assert_eq!(warning.primary.range(), 4..4 + statement.len());
        assert_eq!(warning.primary.text(), statement);
    }
    for (from, broken) in [
        (Typst, "#for i in ("),
        (Latex, r"\documentclass{article"),
        (Latex, r"\unknown{maybe}{more}"),
    ] {
        assert!(
            translate_fragment_with_options(from, broken, options).is_err(),
            "{broken}"
        );
    }
}
#[test]
fn document_markup_preserves_mixed_terminators_and_trailing_spaces() {
    exact(
        "Intro.\n\n= Résumé\r\n\tFirst paragraph.  \r\n\n== Two\n\nWe don't stop.\n=== 三\n",
        "Intro.\n\n\\section{Résumé}\r\n\tFirst paragraph.  \r\n\n\\subsection{Two}\n\nWe don't stop.\n\\subsubsection{三}\n",
    );
}

#[test]
fn precise_eof_and_repeated_delimiter_ranges() {
    // Empty and repeated anchors cannot identify a unique fixture span.
    for (text, range) in [
        ("π\n\\section{open", 16..16),
        (r"$\frac{x}$", 9..10),
        (r"\[\frac{5}\]", 10..11),
        (r"$\frac{x}", 9..9),
    ] {
        let errors = translate_fragment(Latex, text).unwrap_err();
        assert_eq!(errors.len(), 1, "{text:?}");
        let error = &errors[0];
        assert_eq!(error.severity, Severity::Error);
        assert_eq!(error.code, "E_ARITY", "{text:?}");
        assert_eq!(error.primary.range(), range, "{text:?}");
        assert_eq!(error.primary.text(), &text[range]);
    }
}

/// Equal bodies must stay independently editable in either language.
#[test]
fn editing_one_definition_keeps_both_uses_symbolic() {
    use typtwin::{Language, translate_fragment};
    for first in ["A", "B"] {
        let typ = format!("#let leftName = [{first}]\n#let rightName = [A]\n#leftName #rightName");
        let tex = format!(
            "\\newcommand{{\\leftName}}{{{first}}}\n\\newcommand{{\\rightName}}{{A}}\n\\leftName{{}} \\rightName{{}}"
        );
        for (from, source, expected) in
            [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)]
        {
            let out = translate_fragment(from, source).unwrap();
            assert_eq!(out.text(), expected);
            assert!(out.warnings().is_empty());
        }
    }
}

/// Only templates defining all five commands can use compact delimiters.
#[test]
fn template_macros_are_optional_and_require_exactly_one_argument() {
    let options = TranslationOptions {
        latex_compat: true,
        ..TranslationOptions::default()
    };
    for function in ["abs", "norm", "floor", "ceil", "round"] {
        let typ = format!("${function}(x)$");
        let tex = format!(r"$\{function}{{x}}$");
        for (from, input, expected) in [(Typst, &typ, &tex), (Latex, &tex, &typ)] {
            let result = translate_fragment_with_options(from, input, options).unwrap();
            assert_eq!(result.text(), expected);
            assert!(result.warnings().is_empty());
        }
        assert!(translate_fragment(Latex, &tex).is_err());
    }
    for input in [
        r"$\abs$",
        r"$\norm{}$",
        r"$\floor{x}{y}$",
        r"$\left|x\right|$",
    ] {
        assert!(
            translate_fragment_with_options(Latex, input, options).is_err(),
            "{input}"
        );
    }
}

/// Omission cannot change the set of names visible to the remaining text.
#[test]
fn imports_block_output_even_in_drop_mode() {
    let options = TranslationOptions {
        unsupported: UnsupportedPolicy::Drop,
        ..TranslationOptions::default()
    };
    let errors =
        translate_fragment_with_options(Typst, "π\n#import \"names.typ\": *\n$sum$", options)
            .unwrap_err();
    assert_eq!(errors[0].code, "E_IMPORT");
    assert_eq!(errors[0].primary.text(), "#import");
}
