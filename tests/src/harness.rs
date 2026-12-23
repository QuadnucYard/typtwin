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
