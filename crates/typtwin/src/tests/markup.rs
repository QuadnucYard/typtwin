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
fn list_families_are_observable() {
    let numbered = typst::read("+ First").unwrap();
    let bullet = latex::read(r"\begin{itemize}\item First\end{itemize}").unwrap();
    assert!(compare(&numbered, &bullet).is_err());
    assert!(translate_fragment(Latex, r"\begin{enumerate}\item First\end{itemize}").is_err());
}

#[test]
fn descriptions_keep_the_term_with_its_body() {
    let term = typst::read("/ Key: Value").unwrap();
    let wrong = latex::read(r"\begin{description}\item[Other] Value\end{description}").unwrap();
    assert!(compare(&term, &wrong).is_err());
    assert!(
        translate_fragment(Latex, r"\begin{description}\item[] Value\end{description}").is_err()
    );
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

#[test]
fn translates_documents_in_both_directions() {
    let typ = "= Title\r\n\r\nFirst paragraph.\n\n== Details\nLast.";
    let tex = "\\section{Title}\r\n\r\nFirst paragraph.\n\n\\subsection{Details}\nLast.";
    for (from, input, expected) in [(Typst, typ, tex), (Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text().as_bytes(), expected.as_bytes());
        assert!(output.warnings().is_empty());
    }
}

#[test]
fn percent_signs_are_literal_only_in_prose() {
    let typ = "== 50%\r\nπ 20%% and 5%.\n// 100%\n% done";
    let tex = "\\subsection{50\\%}\r\nπ 20\\%\\% and 5\\%.\n% 100%\n\\% done";
    for (from, input, expected) in [(Typst, typ, tex), (Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text(), expected);
        assert!(output.warnings().is_empty());
    }
    let errors = translate_fragment(Latex, r"π 1\% % hidden").unwrap_err();
    assert_eq!(errors[0].primary.text(), "% hidden");
    let errors = translate_fragment(Typst, "π 1% &").unwrap_err();
    assert_eq!(errors[0].primary.text(), "&");
}

#[test]
fn rejects_incomplete_markup_without_returning_a_prefix() {
    let errors = translate_fragment(Latex, "π\n\\section{open").unwrap_err();
    assert_eq!(errors[0].code, "E_ARITY");
    assert_eq!(errors[0].primary.range(), 16..16);
    assert!(translate_fragment(Typst, "Intro\n= ").is_err());
}
#[test]
fn emphasis_cannot_swallow_a_sibling() {
    let typ = "*First _item_* next";
    let tex = r"\textbf{First \emph{item}} next";
    for (from, src, out) in [(Typst, typ, tex), (Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    for (from, src, bad) in [(Typst, "π *open", "*open"), (Latex, r"π \emph{}", "}")] {
        assert_eq!(
            translate_fragment(from, src).unwrap_err()[0].primary.text(),
            bad
        );
    }
}

#[test]
fn literal_code_in_arguments_remains_inert() {
    let typ = "= `a_b(x)`";
    let tex = r"\section{\texttt{a\_b(x)}}";
    for (from, src, out) in [(Typst, typ, tex), (Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    for (from, src, bad) in [(Latex, r"\texttt{a_b}", "{a_b}"), (Typst, "`a#b`", "`a#b`")] {
        assert_eq!(
            translate_fragment(from, src).unwrap_err()[0].primary.text(),
            bad
        );
    }
}

#[test]
fn list_boundaries_preserve_indented_continuations() {
    let typ = "- First\n  More\r\n- *Next*\nAfter";
    let tex = "\\begin{itemize}\\item First\n  More\r\n\\item \\textbf{Next}\\end{itemize}\nAfter";
    for (from, src, out) in [(Typst, typ, tex), (Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    for (from, src) in [
        (Typst, "- One\n  - Nested"),
        (Latex, r"\begin{itemize}\item One"),
    ] {
        assert!(translate_fragment(from, src).is_err());
    }
}

#[test]
fn heading_labels_stay_with_their_title() {
    let typ = "== Rate data <part:week_1-end>\r\nBody";
    let tex = "\\subsection{Rate data}\\label{part:week_1-end}\r\nBody";
    for (from, input, expected) in [(Typst, typ, tex), (Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text(), expected);
        assert!(output.warnings().is_empty());
    }
    let original = typst::read("= One <a>\n= Two").unwrap();
    for changed in [
        "\\section{One}\\label{b}\n\\section{Two}",
        "\\section{One}\n\\section{Two}\\label{a}",
    ] {
        let read = latex::read(changed).unwrap();
        assert_eq!(compare(&original, &read).unwrap_err().code, "E_CHANGED");
    }
}

#[test]
fn heading_labels_require_one_complete_adjacent_key() {
    for (from, input, anchor) in [
        (Typst, "= Title\n<other>", "<other>"),
        (Typst, "= Title <one> <two>", "<one>"),
        (Typst, "= Title <one> more", "<one>"),
        (Latex, r"\section{One}\label{}", "}"),
        (Latex, r"\section{One}\label{a b}", "a b"),
        (Latex, r"\section{One}\label{a", ""),
    ] {
        let errors = translate_fragment(from, input).unwrap_err();
        assert_eq!(errors[0].primary.text(), anchor, "{input}");
    }
}

#[test]
fn duplicate_labels_still_fail_within_one_fragment() {
    for (from, src) in [
        (Typst, "= A <key>\n= B <key>"),
        (Latex, "\\section{A}\\label{key}\n\\section{B}\\label{key}"),
    ] {
        let error = &translate_fragment(from, src).unwrap_err()[0];
        assert_eq!(error.code, "E_AMBIGUOUS");
        assert_eq!(error.primary.range().start, src.rfind("key").unwrap());
    }
}

#[test]
fn references_preserve_external_keys_and_forward_uses() {
    let typ = "See~@one and @book:part_2.\n= First <one>";
    let tex = "See~\\autoref{one} and \\autoref{book:part_2}.\n\\section{First}\\label{one}";
    for (from, src, out) in [(Typst, typ, tex), (Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
}

#[test]
fn standalone_references_cannot_round_trip_as_citations() {
    let errors = translate_fragment(Latex, r"\cite{lost}").unwrap_err();
    assert_eq!(errors[0].code, "E_MODE");
    assert_eq!(errors[0].primary.text(), "lost");
}
