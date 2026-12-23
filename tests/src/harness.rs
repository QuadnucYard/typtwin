//! Exercise discovery and deliberate mismatches outside the passing corpus.

mod suite;

use std::fs;

use tempfile::tempdir;

use self::suite::{Check, discover};

/// Materialize independent synthetic fixture files for the real discovery path.
fn cases(files: &[(&str, &str)]) -> Result<Vec<Check>, String> {
    let dir = tempdir().unwrap();
    for (name, text) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    discover(dir.path())
}

#[test]
fn trial_names_follow_paths_and_authored_directions() {
    let tests = cases(&[
        ("z.typ", "// --- one oneway ---\nOne\n// LaTeX: One\n"),
        ("a/b.tex", "% --- two ---\nTwo\n% Typst: Two\n"),
        ("ignored.bak", "ignored"),
    ])
    .unwrap();
    assert_eq!(
        tests
            .iter()
            .map(|test| test.name.as_str())
            .collect::<Vec<_>>(),
        [
            "file::a::b::two::latex_to_typst",
            "file::a::b::two::typst_to_latex",
            "file::z::one::typst_to_latex",
        ]
    );
    for test in tests {
        test.run().unwrap();
    }
}

#[test]
fn mixed_endings_indentation_and_empty_lines_survive_section_framing() {
    let text = concat!(
        "// --- mixed exact no-eol ---\r\n",
        "First\r\n\r  Body\n\n",
        "// LaTeX:\n",
        "// | First\r\n// |\r// |   Body\n// |\r\n",
    );
    for test in cases(&[("mixed.typ", text)]).unwrap() {
        test.run().unwrap();
    }
}

#[test]
fn a_wrong_answer_identifies_the_fixture_line_and_byte() {
    let text = "// --- wrong ---\nπ\n\tBody\r\n// LaTeX:\n// | π\n// | \tBody\n";
    let tests = cases(&[("wrong.typ", text)]).unwrap();
    let failure = tests[0].run().unwrap_err();
    assert!(
        failure.contains("wrong.typ:6: translation differs at byte 8"),
        "{failure}"
    );
    assert!(failure.contains(r#"- "π\n\tBody\n" <EOF>"#));
    assert!(failure.contains(r#"+ "π\n\tBody\r\n" <EOF>"#));
    assert!(tests[1].run().unwrap_err().contains("wrong.typ:3:"));
}

#[test]
fn bad_sections_and_colliding_identifiers_fail_discovery() {
    let valid = "// --- valid ---\nText\n// LaTeX: Text\n";
    for invalid in [
        "// --- broken\n",
        "// --- case unknown ---\n",
        "// --- case exact exact ---\n",
        "// --- case ---\nText\n",
        "// --- case ---\nText\n// LaTeX:\n",
        "// --- case ---\nText\n// LaTeX: Text\n// LaTeX: Text\n",
        "// --- case ---\nText\n// LaTeX: Text\nunexpected\n",
    ] {
        let error = cases(&[("a.typ", valid), ("b.typ", invalid)])
            .err()
            .expect("invalid fixture");
        assert!(error.starts_with("b.typ:"), "{error}");
    }
    let duplicate = cases(&[("a.typ", &valid.repeat(2))]).err().unwrap();
    assert!(duplicate.contains("a.typ:4: duplicate case"));
    assert!(cases(&[]).is_err());
}

#[test]
fn diagnostic_locations_exclude_directives_and_include_utf8_bytes() {
    let fixture = "% --- command ---\r\nπ\r\n% Error: E_UNKNOWN_COMMAND @ \"\\bad\"\nα \\bad{x}\n";
    let checks = cases(&[("bad.tex", fixture)]).unwrap();
    assert_eq!(checks.len(), 1);
    checks[0].run().unwrap();
    let wrong = fixture.replace("\"\\bad\"", "\"bad\"");
    let failure = cases(&[("bad.tex", &wrong)]).unwrap()[0].run().unwrap_err();
    for detail in ["bad.tex:4:", "8..11", "7..11", "E_UNKNOWN_COMMAND"] {
        assert!(failure.contains(detail), "{failure}");
    }
}

#[test]
fn a_matching_code_on_the_wrong_line_still_fails() {
    let fixture = "// --- item ---\n// Error: E_UNSUPPORTED\nWords\n#for i in (1, 2) [Hello]\n";
    let tests = cases(&[("wrong.typ", fixture)]).unwrap();
    assert!(tests[0].run().unwrap_err().contains("wrong.typ:3:"));
    let moved = fixture.replace(
        "// Error: E_UNSUPPORTED\nWords",
        "Words\n// Error: E_UNSUPPORTED",
    );
    cases(&[("right.typ", &moved)]).unwrap()[0].run().unwrap();
}

#[test]
fn unexpected_success_missing_warnings_and_incomplete_stacks_fail() {
    for (body, expected) in [
        ("// Error: E_UNSUPPORTED\nWords\n", "expected rejection"),
        (
            "// Warning: W_CANONICAL\nWords\n// LaTeX: Words\n",
            "W_CANONICAL",
        ),
        (
            "// Error: E_UNSUPPORTED\n// Error: E_OTHER\n#for i in (1, 2) [Hello]\n",
            "E_OTHER",
        ),
        (
            "// Error: E_OTHER\n#for i in (1, 2) [Hello]\n",
            "E_UNSUPPORTED",
        ),
    ] {
        let fixture = format!("// --- item ---\n{body}");
        let failure = cases(&[("probe.typ", &fixture)]).unwrap()[0]
            .run()
            .unwrap_err();
        assert!(failure.contains(expected), "{failure}");
    }
}

#[test]
fn bad_annotations_fail_before_filtering() {
    for body in [
        "// Error: E_UNSUPPORTED @ \"xx\"\nxxx\n",
        "// Error: E_UNSUPPORTED @ \"missing\"\nxxx\n",
        "// Error: E_UNSUPPORTED @ xx\nxxx\n",
        "// Error: E_UNSUPPORTED\n",
        "// Error: E_UNSUPPORTED\n// Error: E_UNSUPPORTED\nxxx\n",
        "// Error: E_UNSUPPORTED\nxxx\n// LaTeX: xxx\n",
        "// Warning: W_CANONICAL\n// LaTeX: xxx\n",
    ] {
        let fixture = format!("// --- bad ---\n{body}");
        assert!(cases(&[("bad.typ", &fixture)]).is_err(), "{body}");
    }
}

#[test]
fn return_spelling_governs_both_reversed_passes() {
    let text = "% --- return no-eol ---\nOne\n% Typst: One\n% LaTeX:\n% | Two\n";
    let tests = cases(&[("return.tex", text)]).unwrap();
    assert!(
        tests[0]
            .run()
            .unwrap_err()
            .contains("return.tex:5: return differs")
    );
    assert!(
        tests[1]
            .run()
            .unwrap_err()
            .contains("return.tex:5: translation differs")
    );

    // The reverse trial starts from the authored Typst and checks the
    // declared return even if the starting LaTeX was deliberately wrong.
    let independent = text.replace("Typst: One", "Typst: Two");
    let tests = cases(&[("return.tex", &independent)]).unwrap();
    assert!(tests[0].run().is_err());
    tests[1].run().unwrap();
}

#[test]
fn contradictory_return_expectations_fail_discovery() {
    for header in ["oneway", "exact", "oneway exact"] {
        let text = format!("// --- case {header} ---\nOne\n// LaTeX: One\n// Typst: Two\n");
        assert!(cases(&[("return.typ", &text)]).is_err());
    }
    let twice = "// --- case ---\nOne\n// LaTeX: One\n// Typst: One\n// Typst: Two\n";
    assert!(cases(&[("return.typ", twice)]).is_err());
}
