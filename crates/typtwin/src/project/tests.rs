//! Project scope, configured signatures and all-or-nothing batch validation.

use std::{cell::Cell, collections::BTreeMap};

use crate::{Language, Project, compare, read};

/// Two independent files in one scope-free project.
const CONFIG: &str = r#"
version = 1
typst_root = "typst"
latex_root = "latex"
definitions = []
fragments = ["parts/one", "parts/two"]
"#;

#[test]
fn conversion_borrows_each_selected_input_once() {
    /// Count source accesses to catch an extra project pass without timing a test.
    #[derive(Default)]
    struct Buffer {
        /// Number of times the converter borrowed the source text.
        reads: Cell<usize>,
    }

    impl AsRef<str> for Buffer {
        fn as_ref(&self) -> &str {
            self.reads.set(self.reads.get() + 1);
            "Text"
        }
    }

    let project = Project::parse(CONFIG).unwrap();
    for from in [Language::Typst, Language::Latex] {
        let inputs = project
            .paths(from)
            .map(|path| (path, Buffer::default()))
            .collect::<BTreeMap<_, _>>();
        project.translate(from, &inputs).unwrap();
        for buffer in inputs.values() {
            assert_eq!(buffer.reads.get(), 1);
        }
    }
}

#[test]
fn no_batch_for_a_broken_final_input() {
    let project = Project::parse(CONFIG).unwrap();
    let inputs = BTreeMap::from([
        ("parts/one.tex", r"\section{Edited}"),
        ("parts/two.tex", r"$\frac{x}$"),
    ]);
    let errors = project.translate(Language::Latex, &inputs).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path.as_deref(), Some("parts/two.tex"));
    assert_eq!(errors[0].primary.range(), 9..10);
}

#[test]
fn missing_and_invalid_files_are_reported_together() {
    let project = Project::parse(CONFIG).unwrap();
    let inputs = BTreeMap::from([("parts/two.typ", "$frac(x)$")]);
    let errors = project.translate(Language::Typst, &inputs).unwrap_err();
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].primary.text(), "\"parts/one\"");
    assert_eq!(errors[1].path.as_deref(), Some("parts/two.typ"));
}

#[test]
fn shared_names_require_an_exact_header_and_rebuilt_scope() {
    let config = CONFIG
        .replace("[]", "[\"defs\"]")
        .replace(", \"parts/two\"", "");
    let project = Project::parse(&config).unwrap();
    let typ = "#import \"../defs.typ\": *\r\n\r\n  $#k$\n";
    let tex = "\r\n  $\\TsfGGL$\n";
    let mut inputs = BTreeMap::from([("defs.typ", "#let k = $5$\n"), ("parts/one.typ", typ)]);
    let result = project.translate(Language::Typst, &inputs).unwrap();
    assert_eq!(result.files().last().unwrap().1.text(), tex);
    let latex = BTreeMap::from([
        ("defs.tex", "\\newcommand{\\TsfGGL}{\\ensuremath{5}}\n"),
        ("parts/one.tex", tex),
    ]);
    let back = project.translate(Language::Latex, &latex).unwrap();
    assert_eq!(back.files().last().unwrap().1.text(), typ);
    inputs.insert("parts/one.typ", "$#k$\n");
    assert_eq!(
        project.translate(Language::Typst, &inputs).unwrap_err()[0].code,
        "E_IMPORT"
    );
    inputs.insert("parts/one.typ", typ);
    inputs.insert("defs.typ", "#let h = $5$\n");
    assert_eq!(
        project.translate(Language::Typst, &inputs).unwrap_err()[0].code,
        "E_UNRESOLVED"
    );
}

#[test]
fn template_calls_own_their_registered_arguments() {
    let config = format!(
        r#"{CONFIG}
[[math_function]]
typst = "point"
latex = "PointXY"
arity = 2

[[math_function]]
typst = "point"
latex = "PointXYZ"
arity = 3
"#
    );
    let project = Project::parse(&config).unwrap();
    let rules = project.rules();
    let source = read(Language::Typst, "$point(x, y)$", rules, false).unwrap();
    let swapped = read(Language::Latex, r"$\PointXY{y}{x}$", rules, false).unwrap();
    let error = compare(&source, &swapped).unwrap_err();
    assert_eq!(error.primary.text(), "x");
    let typ = BTreeMap::from([
        ("parts/one.typ", "$point(x_i, tau)^2$"),
        ("parts/two.typ", "$point(a, point(x, y), b / c)$"),
    ]);
    let tex = BTreeMap::from([
        ("parts/one.tex", r"$\PointXY{x_{i}}{\tau}^{2}$"),
        (
            "parts/two.tex",
            r"$\PointXYZ{a}{\PointXY{x}{y}}{\frac{b}{c}}$",
        ),
    ]);
    for (from, inputs, expected) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, inputs).unwrap();
        for (path, file) in batch.files() {
            assert_eq!(file.text(), expected[path]);
            assert!(file.warnings().is_empty());
        }
        assert!(
            Project::parse(CONFIG)
                .unwrap()
                .translate(from, inputs)
                .is_err()
        );
    }
    for (from, mut inputs, at, broken, code, anchor) in [
        (
            Language::Typst,
            typ.clone(),
            "parts/one.typ",
            "$point(x)$",
            "E_ARITY",
            ")",
        ),
        (
            Language::Typst,
            typ.clone(),
            "parts/one.typ",
            "$point(x, y,)$",
            "E_ARITY",
            ")",
        ),
        (
            Language::Typst,
            typ.clone(),
            "parts/one.typ",
            "#let point = $4$\n$point(x, y)$",
            "E_NAME_COLLISION",
            "point",
        ),
        (
            Language::Latex,
            tex.clone(),
            "parts/two.tex",
            r"$\PointXY{x}$",
            "E_ARITY",
            "$",
        ),
        (
            Language::Latex,
            tex.clone(),
            "parts/two.tex",
            r"$\PointXY{x}{y}{z}$",
            "E_UNSUPPORTED",
            "{z}",
        ),
    ] {
        inputs.insert(at, broken);
        let errors = project.translate(from, &inputs).unwrap_err();
        assert_eq!(errors[0].path.as_deref(), Some(at));
        assert_eq!(
            (errors[0].code, errors[0].primary.text()),
            (code, anchor),
            "{broken}"
        );
    }
}

#[test]
fn derived_aliases_keep_the_outer_call_in_code_mode() {
    let project = Project::parse(&format!(
        "{CONFIG}\n[[math_function]]\ntypst='mark'\nlatex='Mark'\narity=1"
    ))
    .unwrap();
    let mut typ = BTreeMap::from([
        ("parts/one.typ", "#let tag = mark($x$)"),
        ("parts/two.typ", "ok"),
    ]);
    let mut tex = BTreeMap::from([
        (
            "parts/one.tex",
            r"\newcommand{\TsfLHAGBHCHEHDCPGPGOGFZHEGBGH}{\ensuremath{{\Mark{x}}}}",
        ),
        ("parts/two.tex", "ok"),
    ]);
    for (from, src, out) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        for (key, file) in project.translate(from, src).unwrap().files() {
            assert_eq!(file.text(), out[key]);
        }
    }
    typ.insert("parts/one.typ", "#let tag = mark(x)");
    tex.insert(
        "parts/one.tex",
        r"\newcommand{\TsfLHAGBHCHEHDCPGPGOGFZHEGBGH}{\ensuremath{{x}}}",
    );
    for (from, src) in [(Language::Typst, &typ), (Language::Latex, &tex)] {
        assert!(project.translate(from, src).is_err());
    }
}

#[test]
fn exact_template_source_is_required_in_both_directions() {
    let config = CONFIG
        .replace("[]", "[\"defs\"]")
        .replace(", \"parts/two\"", "");
    let project = Project::parse(&format!(
        r##"{config}
[[template]]
source = '#let tag(s) = smallcaps(s)'
latex = 'TagWord'
text = true
"##
    ))
    .unwrap();
    let typ = BTreeMap::from([
        ("defs.typ", "#let tag(s) = smallcaps(s)"),
        (
            "parts/one.typ",
            "#import \"../defs.typ\": *\n#tag(\"Blue\")",
        ),
    ]);
    let tex = BTreeMap::from([
        ("defs.tex", r"\TsfRequire{TagWord}"),
        ("parts/one.tex", r"\TagWord{Blue}"),
    ]);
    for (from, mut src, out, path, bad) in [
        (
            Language::Typst,
            typ.clone(),
            &tex,
            "defs.typ",
            "#let tag(s) = upper(s)",
        ),
        (
            Language::Latex,
            tex.clone(),
            &typ,
            "defs.tex",
            r"\TsfRequire{Other}",
        ),
    ] {
        for (key, file) in project.translate(from, &src).unwrap().files() {
            assert_eq!(file.text(), out[key]);
        }
        src.insert(path, bad);
        assert_eq!(
            project.translate(from, &src).unwrap_err()[0]
                .path
                .as_deref(),
            Some(path)
        );
    }
}

#[test]
fn float_identity_comes_from_the_target() {
    let project = Project::parse(&format!(
        r#"{CONFIG}
[[float]]
typst = "../charts/map.typ"
latex = "plots/map.tex"
kind = "figure"
scope = "parent"
explicit_kind = true
"#
    ))
    .unwrap();
    let typ = r#"#figure(
  scope: "parent",
  placement: top,
  kind: image,
  caption: [North *shore*],
  include "../charts/map.typ",
) <tab:map>"#;
    let tex = r"\begin{figure*}[t]
  \centering
  \input{plots/map.tex}
  \caption{North \textbf{shore}}\label{tab:map}
\end{figure*}";
    for (from, src, out, other, call, broken) in [
        (
            Language::Typst,
            typ,
            tex,
            "parts/two.typ",
            "@tab:map",
            typ.replace("image", "table"),
        ),
        (
            Language::Latex,
            tex,
            typ,
            "parts/two.tex",
            r"\autoref{tab:map}",
            tex.replace("figure*", "table*"),
        ),
    ] {
        let path = project.paths(from).next().unwrap();
        let mut buffers = BTreeMap::from([(path, src), (other, call)]);
        assert_eq!(
            project
                .translate(from, &buffers)
                .unwrap()
                .files()
                .next()
                .unwrap()
                .1
                .text(),
            out
        );
        buffers.insert(path, &broken);
        let error = &project.translate(from, &buffers).unwrap_err()[0];
        assert_eq!(error.path.as_deref(), Some(path));
        assert!(!error.primary.text().is_empty());
    }
}
