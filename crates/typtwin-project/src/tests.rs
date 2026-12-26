//! Manifest options, registration conflicts and selected file identities.

use typtwin_model::{Language, TypstFractionStyle};

use super::Manifest;

/// Minimal configuration with a nested fragment.
const CONFIG: &str = r#"
version = 1
typst_root = "typst"
latex_root = "latex"
definitions = []
fragments = ["parts/one"]
"#;

#[test]
fn unfinished_table_headers_point_to_the_opener_at_eof() {
    for prefix in ["", "# π\r\n  ", CONFIG] {
        let text = format!("{prefix}[");
        let error = Manifest::parse(&text).unwrap_err();
        assert_eq!(error.primary.range(), prefix.len()..text.len());
    }
    for text in ["[[", "fragments = [", "fragments = [\n[", "value = '''\n["] {
        let error = Manifest::parse(text).unwrap_err();
        assert_eq!(error.primary.range(), text.len()..text.len(), "{text}");
    }
}

#[test]
fn compatibility_is_opt_in_and_boolean() {
    assert!(!Manifest::parse(CONFIG).unwrap().options.latex_compat);
    assert!(
        Manifest::parse(&format!("{CONFIG}latex_compat = true"))
            .unwrap()
            .options
            .latex_compat
    );
    let error = Manifest::parse(&format!("{CONFIG}latex_compat = \"yes\"")).unwrap_err();
    assert_eq!(error.code, "E_CONFIG");
    assert_eq!(error.primary.text(), r#""yes""#);
}

#[test]
fn fraction_policy_requires_a_known_style() {
    for (name, style) in [
        ("auto", TypstFractionStyle::Auto),
        ("frac", TypstFractionStyle::Frac),
        ("slash", TypstFractionStyle::Slash),
    ] {
        let config = format!("{CONFIG}typst_fraction_style = \"{name}\"");
        assert_eq!(
            Manifest::parse(&config)
                .unwrap()
                .options
                .typst_fraction_style,
            style
        );
    }
    let error =
        Manifest::parse(&format!("{CONFIG}typst_fraction_style = \"unknown\"")).unwrap_err();
    assert_eq!(error.code, "E_CONFIG");
    assert_eq!(error.primary.text(), r#""unknown""#);
}

#[test]
fn pairs_only_selected_stems() {
    let project = Manifest::parse(CONFIG).unwrap();
    assert_eq!(project.root(Language::Typst), "typst");
    assert_eq!(project.files.len(), 1);
    assert_eq!(project.files[0].path(Language::Typst), "parts/one.typ");
    assert_eq!(project.files[0].path(Language::Latex), "parts/one.tex");
}

#[test]
fn rejects_ambiguous_or_unmanaged_selections() {
    for stem in [
        "",
        "/x",
        "../x",
        "a//b",
        "./x",
        "a/../x",
        "C:/x",
        r"a\\b",
        "main",
        "layout",
        "template",
        ".typtwin/x",
        "con",
        "file.tex",
        r#"x", "X"#,
        r#"x", "x"#,
    ] {
        let text = CONFIG.replace("parts/one", stem);
        assert_eq!(
            Manifest::parse(&text).unwrap_err().code,
            "E_CONFIG",
            "{stem}"
        );
    }
    assert!(Manifest::parse(&CONFIG.replace("\"latex\"", "\"typst/other\"")).is_err());
    assert!(Manifest::parse(&CONFIG.replace("[]", "[\"defs\", \"other\"]")).is_err());
}

#[test]
fn identifies_the_actual_setting_or_value() {
    let error = Manifest::parse(&format!("{CONFIG}extra = true")).unwrap_err();
    assert_eq!(error.primary.text(), "extra");
    let error = Manifest::parse(&CONFIG.replace("parts/one", "../x")).unwrap_err();
    assert_eq!(error.primary.text(), "\"../x\"");
}

#[test]
fn shared_visibility_uses_the_selected_relative_module() {
    let config = CONFIG.replace("[]", "[\"defs\"]");
    let project = Manifest::parse(&config).unwrap();
    assert!(project.files[0].definition);
    assert_eq!(project.files[1].import.as_deref(), Some("../defs.typ"));
    assert!(Manifest::parse(&config.replace("parts/one", "defs")).is_err());
}

#[test]
fn math_function_signatures_require_unique_reversible_names() {
    let signature = "[[math_function]]\ntypst = \"point\"\nlatex = \"PointXY\"\narity = 2\n";
    for (bad, anchor) in [
        (signature.replace("point", "tau"), "\"tau\""),
        (signature.replace("PointXY", "section"), "\"section\""),
        (signature.replace("PointXY", "TsfGXY"), "\"TsfGXY\""),
        (signature.replace("PointXY", "Point2"), "\"Point2\""),
        (signature.replace("2", "4"), "4"),
        (format!("{signature}{signature}"), "\"point\""),
        (
            format!("{signature}{}", signature.replace("2", "3")),
            "\"PointXY\"",
        ),
        (format!("{signature}extra = true"), "extra"),
    ] {
        let error = Manifest::parse(&format!("{CONFIG}{bad}")).unwrap_err();
        assert_eq!(error.code, "E_CONFIG");
        assert_eq!(error.primary.text(), anchor);
    }
}

#[test]
fn configured_helpers_cannot_capture_builtin_calls() {
    let config = CONFIG.replace("[]", r#"["defs"]"#);
    for name in ["image", "cases", "figure", "table"] {
        let template =
            format!("{config}[[template]]\nsource = '#let {name}(x) = x'\nlatex = 'Helper'\n");
        let function =
            format!("{config}[[math_function]]\ntypst = '{name}'\nlatex = 'Helper'\narity = 1\n");
        for manifest in [template, function] {
            let error = Manifest::parse(&manifest).unwrap_err();
            assert_eq!(error.code, "E_CONFIG");
            assert!(error.primary.text().contains(name));
        }
    }
}

#[test]
fn invalid_registrations_cover_their_header_and_fields_only() {
    for declaration in [
        "[[template]]\nsource = '#let image(x) = x'\nlatex = 'Helper'",
        "[[math_function]]\r\ntypst = 'point'\r\nlatex = 'PointXY'",
        "[[float]]\nkind = 'π'",
        "[[float]]",
    ] {
        let text = format!("{CONFIG}  {declaration} # trailing\n[[float]]\n");
        let error = Manifest::parse(&text).unwrap_err();
        assert_eq!(error.primary.text(), declaration);
    }
}

#[test]
fn external_floats_cannot_include_selected_files() {
    let config = CONFIG
        .replace("[]", r#"["defs"]"#)
        .replace("parts/one", r#"parts/one", "other/two", "intro"#);
    for (typst, latex, conflict) in [
        ("plot.typ", "parts/one.tex", "parts/one.tex"),
        ("plot.typ", "DEFS.tex", "DEFS.tex"),
        ("one.typ", "plot.tex", "one.typ"),
        ("two.typ", "plot.tex", "two.typ"),
        ("../OTHER/Two.typ", "plot.tex", "../OTHER/Two.typ"),
        ("../defs.typ", "plot.tex", "../defs.typ"),
        ("../typst/intro.typ", "plot.tex", "../typst/intro.typ"),
    ] {
        let text =
            format!("{config}[[float]]\ntypst = '{typst}'\nlatex = '{latex}'\nkind = 'figure'\n");
        let error = Manifest::parse(&text).unwrap_err();
        assert_eq!(error.code, "E_CONFIG");
        assert_eq!(error.primary.text(), format!("'{conflict}'"));
    }
}

#[test]
fn float_paths_use_their_own_base_directories() {
    let text =
        format!("{CONFIG}[[float]]\ntypst = 'parts/one.typ'\nlatex = 'one.tex'\nkind = 'table'\n");
    // The Typst target is parts/parts/one.typ. The TeX input is at the root.
    assert!(Manifest::parse(&text).is_ok());
}
