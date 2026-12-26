//! Validate membership, pairing and scope without filesystem access.

#![cfg(feature = "project")]

use std::collections::BTreeMap;

use typtwin::{Language, Project};

/// Two independent source files in manifest order.
const CONFIG: &str = r#"version = 1
typst_root = "typst"
latex_root = "latex"
definitions = []
fragments = ["parts/one", "parts/two"]
"#;

#[test]
fn manifest_order_and_selection_ignore_unrelated_buffers() {
    let project = Project::parse(CONFIG).unwrap();
    let typst = [("parts/one.typ", "= Opening"), ("parts/two.typ", "Closing")];
    let latex = [
        ("parts/one.tex", r"\section{Opening}"),
        ("parts/two.tex", "Closing"),
    ];
    for (from, source, expected) in [
        (Language::Typst, typst, latex),
        (Language::Latex, latex, typst),
    ] {
        assert_eq!(
            project.paths(from).collect::<Vec<_>>(),
            source.map(|(path, _)| path)
        );
        let mut inputs = BTreeMap::from(source);
        inputs.insert("unselected", "unsupported #code");
        let result = project.translate(from, &inputs).unwrap();
        assert_eq!(result.files().len(), expected.len());
        for ((path, output), (name, text)) in result.files().zip(expected) {
            assert_eq!(path, name);
            assert!(output.warnings().is_empty());
            assert_eq!(output.text().as_bytes(), text.as_bytes());
        }
    }
}

#[test]
fn final_error_withholds_the_batch_and_names_the_original_path() {
    let project = Project::parse(CONFIG).unwrap();
    let inputs = BTreeMap::from([
        ("parts/one.tex", r"$\frac{z}{y}$"),
        ("parts/two.tex", r"$\frac{a}$"),
    ]);
    let errors = project.translate(Language::Latex, &inputs).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "E_ARITY");
    assert_eq!(errors[0].path.as_deref(), Some("parts/two.tex"));
    assert_eq!(errors[0].primary.range(), 9..10);
    let error = Project::parse(&CONFIG.replace("parts/one", "../one")).unwrap_err();
    assert_eq!(error[0].code, "E_CONFIG");
    assert_eq!(error[0].primary.text(), "\"../one\"");
}

#[test]
fn project_locals_are_qualified_and_never_leak() {
    let project =
        Project::parse(&CONFIG.replace("\"parts/one\", \"parts/two\"", "\"one\", \"two\""))
            .unwrap();
    let mut inputs = BTreeMap::from([("one.typ", "#let k = $5$\n$#k$"), ("two.typ", "$#k$")]);
    let errors = project.translate(Language::Typst, &inputs).unwrap_err();
    assert_eq!(errors[0].path.as_deref(), Some("two.typ"));
    inputs.insert("two.typ", "Plain");
    let batch = project.translate(Language::Typst, &inputs).unwrap();
    let tex = "\\newcommand{\\TsfLGPGOGFZGL}{\\ensuremath{5}}\n$\\TsfLGPGOGFZGL$";
    assert_eq!(batch.files().next().unwrap().1.text(), tex);
    let buffers = BTreeMap::from([("one.tex", tex), ("two.tex", "Plain")]);
    let back = project.translate(Language::Latex, &buffers).unwrap();
    assert_eq!(back.files().next().unwrap().1.text(), inputs["one.typ"]);
}

#[test]
fn compatibility_applies_to_the_whole_batch_without_reading_the_template() {
    let project = Project::parse(&format!("{CONFIG}latex_compat = true")).unwrap();
    let typ = [
        ("parts/one.typ", "$abs(x)$"),
        ("parts/two.typ", "$ ceil(norm(y)) $"),
    ];
    let tex = [
        ("parts/one.tex", r"$\abs{x}$"),
        ("parts/two.tex", r"\[\ceil{\norm{y}}\]"),
    ];
    for (from, inputs, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        let batch = project.translate(from, &BTreeMap::from(inputs)).unwrap();
        assert_eq!(
            batch
                .files()
                .map(|(path, file)| (path, file.text()))
                .collect::<Vec<_>>(),
            expected
        );
    }
    let mut inputs = BTreeMap::from(tex);
    inputs.insert("parts/two.tex", r"$\ceil{}$");
    let errors = project.translate(Language::Latex, &inputs).unwrap_err();
    assert_eq!(errors[0].path.as_deref(), Some("parts/two.tex"));
    assert_eq!(errors[0].code, "E_ARITY");
}
