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

/// A single definition exported to one nested document.
const SHARED: &str = r#"version = 1
typst_root = "typst"
latex_root = "latex"
definitions = ["defs"]
fragments = ["parts/one"]
"#;

#[test]
fn standalone_comments_in_shared_files_and_after_imports() {
    let project = Project::parse(SHARED).unwrap();
    let typ = BTreeMap::from([
        (
            "defs.typ",
            "/* notes */\n// #let hidden = $1$\r\n#let k = $5$\n",
        ),
        (
            "parts/one.typ",
            "#import \"../defs.typ\": *\r\n  /* note\r\n  */\n  // note\r\n\n$#k$",
        ),
    ]);
    let tex = BTreeMap::from([
        (
            "defs.tex",
            "%|/* notes */\n% #let hidden = $1$\r\n\\newcommand{\\TsfGGL}{\\ensuremath{5}}\n",
        ),
        (
            "parts/one.tex",
            "%|  /* note\r\n%|  */\n  % note\r\n\n$\\TsfGGL$",
        ),
    ]);
    for (from, inputs, expected) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, inputs).unwrap();
        for (path, file) in batch.files() {
            assert_eq!(file.text(), expected[path]);
            assert!(file.warnings().is_empty());
        }
    }
}

#[test]
fn translated_buffers_can_supply_the_reverse_batch() {
    let project = Project::parse(SHARED).unwrap();
    let inputs = BTreeMap::from([
        ("defs.typ", "#let k = $5$\n"),
        ("parts/one.typ", "#import \"../defs.typ\": *\n$#k$\n"),
    ]);
    let translated = project.translate(Language::Typst, &inputs).unwrap();
    let buffers = translated
        .files()
        .map(|(path, file)| (path, file.text()))
        .collect();
    let back = project.translate(Language::Latex, &buffers).unwrap();
    let returned = back
        .files()
        .map(|(path, file)| (path, file.text()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(returned, inputs);
}

#[test]
fn irrecoverable_imports_block_the_whole_batch() {
    let project = Project::parse(SHARED).unwrap();
    for header in [
        "#import \"../defs.typ\": *\r\n",
        "#import \"../other.typ\": *\n",
        "#import \"../defs.typ\": k\n",
    ] {
        let source = format!("{header}$#k$\n");
        let inputs = BTreeMap::from([
            ("defs.typ", "#let k = $5$\n"),
            ("parts/one.typ", source.as_str()),
        ]);
        let errors = project.translate(Language::Typst, &inputs).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, "E_IMPORT");
        assert_eq!(errors[0].path.as_deref(), Some("parts/one.typ"));
        assert_eq!(errors[0].primary.range(), 0..header.len());
    }
}

#[test]
fn local_shadowing_identifies_the_shared_declaration() {
    let project = Project::parse(SHARED).unwrap();
    let source = "#import \"../defs.typ\": *\n#let k = $6$\n";
    let inputs = BTreeMap::from([("defs.typ", "#let k = $5$\n"), ("parts/one.typ", source)]);
    let errors = project.translate(Language::Typst, &inputs).unwrap_err();
    assert_eq!(errors[0].code, "E_NAME_COLLISION");
    let earlier = errors[0].related.as_ref().unwrap();
    assert_eq!(earlier.path.as_deref(), Some("defs.typ"));
    assert_eq!(earlier.span.range(), 5..6);
}

#[test]
fn qualified_commands_cannot_hide_a_shared_typst_name() {
    let project = Project::parse(&SHARED.replace("parts/one", "one")).unwrap();
    // These distinct LaTeX commands both decode to `k`.
    let inputs = BTreeMap::from([
        ("defs.tex", r"\newcommand{\TsfGGL}{A}"),
        ("one.tex", r"\newcommand{\TsfLGPGOGFZGL}{B}"),
    ]);
    let errors = project.translate(Language::Latex, &inputs).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "E_NAME_COLLISION");
    assert_eq!(errors[0].path.as_deref(), Some("one.tex"));
    assert_eq!(errors[0].primary.text(), "TsfLGPGOGFZGL");
    let earlier = errors[0].related.as_ref().unwrap();
    assert_eq!(earlier.path.as_deref(), Some("defs.tex"));
    assert_eq!(earlier.span.text(), "TsfGGL");
}

#[test]
fn an_encoded_command_can_also_be_a_distinct_typst_name() {
    let project = Project::parse(&SHARED.replace("parts/one", "one")).unwrap();
    let typ = BTreeMap::from([
        ("defs.typ", "#let k = [A]"),
        (
            "one.typ",
            "#import \"defs.typ\": *\n#let TsfGGL = [B]\n#k #TsfGGL",
        ),
    ]);
    let tex = BTreeMap::from([
        ("defs.tex", r"\newcommand{\TsfGGL}{A}"),
        (
            "one.tex",
            "\\newcommand{\\TsfLGPGOGFZFEHDGGEHEHEM}{B}\n\\TsfGGL{} \\TsfLGPGOGFZFEHDGGEHEHEM{}",
        ),
    ]);
    for (from, inputs, expected) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, inputs).unwrap();
        assert_eq!(batch.files().len(), 2);
        for (path, file) in batch.files() {
            assert_eq!(file.text(), expected[path]);
            assert!(file.warnings().is_empty());
        }
    }
}

#[test]
fn editing_shared_content_keeps_each_symbolic_use_in_place() {
    let project = Project::parse(SHARED).unwrap();
    for (definition, command) in [
        ("#let port = [East]", r"\newcommand{\port}{East}"),
        ("#let port = [West]", r"\newcommand{\port}{West}"),
    ] {
        let typ = BTreeMap::from([
            ("defs.typ", definition),
            (
                "parts/one.typ",
                "#import \"../defs.typ\": *\n= #port <end>\nAt #port, then #port again.",
            ),
        ]);
        let tex = BTreeMap::from([
            ("defs.tex", command),
            (
                "parts/one.tex",
                "\\section{\\port{}}\\label{end}\nAt \\port{}, then \\port{} again.",
            ),
        ]);
        for (from, inputs, expected) in
            [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)]
        {
            let batch = project.translate(from, inputs).unwrap();
            assert_eq!(batch.files().len(), 2);
            for (path, file) in batch.files() {
                assert_eq!(file.text(), expected[path]);
                assert!(file.warnings().is_empty());
            }
        }
    }
}

#[test]
fn editing_a_shared_integer_changes_only_the_declaration() {
    let project = Project::parse(SHARED).unwrap();
    for (definition, command) in [
        ("#let days = $14$", r"\newcommand{\days}{\ensuremath{14}}"),
        ("#let days = $21$", r"\newcommand{\days}{\ensuremath{21}}"),
    ] {
        let typ = [
            ("defs.typ", definition),
            (
                "parts/one.typ",
                "#import \"../defs.typ\": *\nReturn in $#days$ days.",
            ),
        ];
        let tex = [
            ("defs.tex", command),
            ("parts/one.tex", r"Return in $\days$ days."),
        ];
        for (from, inputs, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
            let batch = project.translate(from, &BTreeMap::from(inputs)).unwrap();
            let output: Vec<_> = batch
                .files()
                .map(|(path, file)| (path, file.text()))
                .collect();
            assert_eq!(output, expected);
        }
    }
}

#[test]
fn shared_counts_remain_symbolic_inside_an_average() {
    let project = Project::parse(SHARED).unwrap();
    let typ = [
        ("defs.typ", "#let visits = $85$\n"),
        (
            "parts/one.typ",
            "#import \"../defs.typ\": *\r\n= Week\r\n$ a = frac(#visits + x - y, 7) $",
        ),
    ];
    let tex = [
        ("defs.tex", "\\newcommand{\\visits}{\\ensuremath{85}}\n"),
        (
            "parts/one.tex",
            "\\section{Week}\r\n\\[a = \\frac{\\visits + x - y}{7}\\]",
        ),
    ];
    for (from, inputs, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        let mut buffers = BTreeMap::from(inputs);
        let batch = project.translate(from, &buffers).unwrap();
        let output: Vec<_> = batch
            .files()
            .map(|(path, file)| (path, file.text()))
            .collect();
        assert_eq!(output, expected);
        buffers.insert(inputs[0].0, "");
        let errors = project.translate(from, &buffers).unwrap_err();
        assert_eq!(errors[0].code, "E_UNRESOLVED");
        assert_eq!(errors[0].primary.text(), "visits");
        assert_eq!(errors[0].path.as_deref(), Some(inputs[1].0));
    }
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

#[test]
fn project_fraction_policy_composes_with_template_macros() {
    let project = Project::parse(&format!(
        "{SHARED}latex_compat = true\ntypst_fraction_style = \"slash\""
    ))
    .unwrap();
    let mut typ = BTreeMap::from([
        ("defs.typ", "#let days = $14$\n"),
        (
            "parts/one.typ",
            "#import \"../defs.typ\": *\n$abs((x + y) / #days)$",
        ),
    ]);
    let tex = BTreeMap::from([
        ("defs.tex", "\\newcommand{\\days}{\\ensuremath{14}}\n"),
        ("parts/one.tex", r"$\abs{\frac{x + y}{\days}}$"),
    ]);
    for (from, inputs, expected) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, inputs).unwrap();
        for (path, output) in batch.files() {
            assert_eq!(output.text(), expected[path]);
            assert!(output.warnings().is_empty());
        }
    }
    typ.insert(
        "parts/one.typ",
        "#import \"../defs.typ\": *\n$abs(frac(x + y, #days))$",
    );
    let result = project.translate(Language::Typst, &typ).unwrap();
    let (_, file) = result.files().last().unwrap();
    let [warning] = file.warnings() else {
        panic!("expected a fraction spelling change")
    };
    assert_eq!(warning.path.as_deref(), Some("parts/one.typ"));
    assert_eq!(warning.primary.text(), "frac(x + y, #days)");
    assert_eq!(file.text(), tex["parts/one.tex"]);
}

#[test]
fn fragments_preserve_external_references_and_check_labels_independently() {
    let project = Project::parse(CONFIG).unwrap();
    let typ = BTreeMap::from([
        ("parts/one.typ", "= One <same>\nSee @outside."),
        ("parts/two.typ", "= Two <same>"),
    ]);
    let tex = BTreeMap::from([
        (
            "parts/one.tex",
            "\\section{One}\\label{same}\nSee \\autoref{outside}.",
        ),
        ("parts/two.tex", r"\section{Two}\label{same}"),
    ]);
    for (from, src, out) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, src).unwrap();
        assert_eq!(batch.files().len(), 2);
        for (path, file) in batch.files() {
            assert_eq!(file.text(), out[path]);
            assert!(file.warnings().is_empty());
        }
    }
}

#[test]
fn only_configured_keys_round_trip_as_citations() {
    let config = format!("{CONFIG}citation_keys=['survey_1','survey_2']");
    let project = Project::parse(&config).unwrap();
    let mut typ = BTreeMap::from([
        ("parts/one.typ", "@next~@survey_1@survey_2"),
        ("parts/two.typ", "= Later <next>"),
    ]);
    let mut tex = BTreeMap::from([
        (
            "parts/one.tex",
            r"\autoref{next}~\cite{survey_1}\cite{survey_2}",
        ),
        ("parts/two.tex", r"\section{Later}\label{next}"),
    ]);
    for (from, src, out) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        for (key, file) in project.translate(from, src).unwrap().files() {
            assert_eq!(file.text(), out[key]);
        }
    }
    typ.insert("parts/two.typ", "= Changed <survey_1>");
    let errors = project.translate(Language::Typst, &typ).unwrap_err();
    assert_eq!(errors[0].code, "E_AMBIGUOUS");
    assert_eq!(errors[0].primary.text(), "survey_1");
    for (call, key) in [
        (r"\autoref{survey_1}", "survey_1"),
        (r"\cite{outside}", "outside"),
    ] {
        tex.insert("parts/one.tex", call);
        let errors = project.translate(Language::Latex, &tex).unwrap_err();
        assert_eq!(errors[0].code, "E_MODE");
        assert_eq!(errors[0].primary.text(), key);
    }
}

/// A later owner must be visible even when the use is nested in a list.
#[test]
fn resolve_keys_after_collecting_the_complete_selection() {
    use typtwin::Target;
    let project = Project::parse(&format!("{CONFIG}citation_keys=['paper']")).unwrap();
    for (from, first, second) in [
        (
            Language::Typst,
            "= Map <map>\n- π *@next* @map @paper @outside\n// @ignored",
            "= Next <next>",
        ),
        (
            Language::Latex,
            "\\section{Map}\\label{map}\n\\begin{itemize}\\item π \\textbf{\\autoref{next}} \\autoref{map} \\cite{paper} \\autoref{outside}\\end{itemize}\n% @ignored",
            r"\section{Next}\label{next}",
        ),
    ] {
        let paths: Vec<_> = project.paths(from).collect();
        let inputs = BTreeMap::from([(paths[0], first), (paths[1], second)]);
        let batch = project.translate(from, &inputs).unwrap();
        let uses = batch.references();
        assert_eq!(uses.len(), 4);
        for (use_site, owner) in uses.iter().zip([paths[1], paths[0]]) {
            assert_eq!(use_site.path, paths[0]);
            let Target::Label { path, range } = &use_site.target else {
                panic!("missing label")
            };
            assert_eq!(path, owner);
            assert_eq!(&inputs[owner][range.clone()], use_site.key);
            assert_eq!(&first[use_site.range.clone()], use_site.key);
        }
        assert_eq!(uses[2].target, Target::Citation);
        assert_eq!(uses[3].target, Target::External);
    }
}

/// Independent files can share an unused key, but a use needs a unique owner.
#[test]
fn competing_targets_block_the_whole_batch() {
    let project = Project::parse(CONFIG).unwrap();
    let errors = project
        .translate(
            Language::Typst,
            &BTreeMap::from([
                ("parts/one.typ", "= One <key>\n@key"),
                ("parts/two.typ", "= Two <key>"),
            ]),
        )
        .unwrap_err();
    assert_eq!(errors[0].path.as_deref(), Some("parts/one.typ"));
    assert_eq!(errors[0].code, "E_AMBIGUOUS");
    assert_eq!(errors[0].primary.range(), 13..16);
}

#[test]
fn a_section_uses_a_template_call_and_an_editable_shared_name() {
    let project = Project::parse(&format!(
        r#"{SHARED}
[[math_function]]
typst = "point"
latex = "PointXY"
arity = 2
"#
    ))
    .unwrap();
    let typ = BTreeMap::from([
        ("defs.typ", "#let region = [East]\n"),
        (
            "parts/one.typ",
            "#import \"../defs.typ\": *\r\n// 20%\r\n= #region <sec:region>\n\nAt $point(x_i, tau)$, #region grew 5%.",
        ),
    ]);
    let tex = BTreeMap::from([
        ("defs.tex", "\\newcommand{\\region}{East}\n"),
        (
            "parts/one.tex",
            "% 20%\r\n\\section{\\region{}}\\label{sec:region}\n\nAt $\\PointXY{x_{i}}{\\tau}$, \\region{} grew 5\\%.",
        ),
    ]);
    for (from, inputs, expected) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        let batch = project.translate(from, inputs).unwrap();
        assert_eq!(batch.files().len(), expected.len());
        for (path, file) in batch.files() {
            assert_eq!(file.text(), expected[path]);
            assert!(file.warnings().is_empty());
        }
    }
    for (from, mut inputs, path, bad, anchor) in [
        (
            Language::Typst,
            typ,
            "parts/one.typ",
            "#import \"../defs.typ\": *\n$point(x, y, z)$",
            ")",
        ),
        (
            Language::Latex,
            tex,
            "parts/one.tex",
            r"$\PointXY{x}{}$",
            "}",
        ),
    ] {
        inputs.insert(path, bad);
        let errors = project.translate(from, &inputs).unwrap_err();
        assert_eq!(errors[0].path.as_deref(), Some(path));
        assert_eq!(errors[0].code, "E_ARITY");
        assert_eq!(errors[0].primary.text(), anchor);
    }
}

#[test]
fn paired_templates_require_explicit_shared_declarations() {
    let config = CONFIG
        .replace("[]", "[\"defs\"]")
        .replace(", \"parts/two\"", "");
    let project = Project::parse(&format!(
        r##"{config}
[[template]]
source = '#let glow(x) = $hat(#x)$'
latex = 'GlowMark'
[[math_function]]
typst = 'glow'
latex = 'GlowMark'
arity = 1
"##
    ))
    .unwrap();
    let mut typ = BTreeMap::from([
        (
            "defs.typ",
            "#let glow(x) = $hat(#x)$\n#let light = glow($x$)",
        ),
        ("parts/one.typ", "#import \"../defs.typ\": *\n$glow(a)$"),
    ]);
    let mut tex = BTreeMap::from([
        (
            "defs.tex",
            "\\TsfRequire{GlowMark}\n\\newcommand{\\light}{\\ensuremath{{\\GlowMark{x}}}}",
        ),
        ("parts/one.tex", r"$\GlowMark{a}$"),
    ]);
    for (from, src, out) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        for (key, file) in project.translate(from, src).unwrap().files() {
            assert_eq!(file.text(), out[key]);
        }
    }
    typ.insert("defs.typ", "");
    assert_eq!(
        project.translate(Language::Typst, &typ).unwrap_err()[0].code,
        "E_TEMPLATE"
    );
    tex.insert("parts/one.tex", r"$\GlowMark{}$");
    assert_eq!(
        project.translate(Language::Latex, &tex).unwrap_err()[0]
            .primary
            .text(),
        "}"
    );
}

#[test]
fn a_float_requires_the_builtins_spelled_in_its_typst_wrapper() {
    let config = format!("{SHARED}[[float]]\ntypst='map.typ'\nlatex='map.tex'\nkind='figure'\n");
    let project = Project::parse(&format!("{config}explicit_kind=true")).unwrap();
    let typ = r#"#import "../defs.typ": *
#figure(
  placement: top,
  kind: image,
  caption: [Map],
  include "map.typ",
) <map>"#;
    let tex = r"\begin{figure}[t]
  \centering
  \input{map.tex}
  \caption{Map}\label{map}
\end{figure}";
    for (name, command) in [
        ("figure", "figure"),
        ("top", "TsfGHEGPHA"),
        ("image", "image"),
    ] {
        let definition = format!("#let {name} = [East]");
        let macro_def = format!(r"\newcommand{{\{command}}}{{East}}");
        for (from, spelling, decl, call) in [
            (Language::Typst, name, definition.as_str(), typ),
            (Language::Latex, command, macro_def.as_str(), tex),
        ] {
            let mut paths = project.paths(from);
            let defs = paths.next().unwrap();
            let body = paths.next().unwrap();
            let inputs = BTreeMap::from([(defs, decl), (body, call)]);
            let errors = project.translate(from, &inputs).unwrap_err();
            assert_eq!(errors[0].code, "E_NAME_COLLISION");
            assert_eq!(errors[0].path.as_deref(), Some(body));
            let earlier = errors[0].related.as_ref().unwrap();
            assert_eq!(earlier.path.as_deref(), Some(defs));
            assert_eq!(earlier.span.text(), spelling);
        }
    }

    // An inferred kind introduces no use of the name in the section.
    let implicit = Project::parse(&config).unwrap();
    let typ = typ.replace("  kind: image,\n", "");
    let inputs = BTreeMap::from([
        ("defs.tex", r"\newcommand{\image}{East}"),
        ("parts/one.tex", tex),
    ]);
    let batch = implicit.translate(Language::Latex, &inputs).unwrap();
    assert_eq!(batch.files().last().unwrap().1.text(), typ);
}

#[test]
fn table_calls_ignore_missing_and_unsupported_external_bodies() {
    let config = format!(
        r#"{CONFIG}
[[float]]
typst="../charts/wind.typ"
latex="figs/wind.tex"
kind="table"
"#
    );
    let project = Project::parse(&config).unwrap();
    let typ = r#"#figure(
  placement: top,
  caption: [Mean `speed` and $x_i$],
  include "../charts/wind.typ",
) <wind>"#;
    let tex = r"\begin{table}[t]
  \centering
  \caption{Mean \texttt{speed} and $x_{i}$}\label{wind}
  \input{figs/wind.tex}
\end{table}";
    for (from, src, out, external) in [
        (Language::Typst, typ, tex, "charts/wind.typ"),
        (Language::Latex, tex, typ, "figs/wind.tex"),
    ] {
        let mut paths = project.paths(from);
        let path = paths.next().unwrap();
        let mut buffers = BTreeMap::from([(path, src), (paths.next().unwrap(), "Body")]);
        for _ in 0..2 {
            let batch = project.translate(from, &buffers).unwrap();
            assert_eq!(batch.files().len(), 2);
            assert_eq!(batch.files().next().unwrap().1.text(), out);
            buffers.insert(external, "#show \\unknown {{{");
        }
        let bad = src.replace("wind.", "mist.");
        buffers.insert(path, &bad);
        let error = &project.translate(from, &buffers).unwrap_err()[0];
        assert_eq!(error.code, "E_TARGET");
        assert!(error.primary.text().contains("mist."));
    }
    assert!(Project::parse(&config.replace("figs/wind", "../escape")).is_err());
}
