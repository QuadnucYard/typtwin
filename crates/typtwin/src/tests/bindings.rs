//! Visibility and reversible names for declared content and math.

use typtwin_resolve::{Module, Scope};

use crate::{Language, translate_fragment};

#[test]
fn formula_aliases_leave_arguments_visible() {
    let typ = "#let flow = $op(\"measure\")$\n#let mean = $flow_1$\n#mean $flow(x, y) + mean$";
    let tex = "\\newcommand{\\flow}{\\ensuremath{\\operatorname{measure}}}\n\\newcommand{\\mean}{\\ensuremath{\\flow_{1}}}\n\\mean{} $\\flow(x, y) + \\mean$";
    for (from, src, out) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    for (from, src, bad) in [
        (Language::Typst, "#let rate = $rate$", "rate"),
        (
            Language::Latex,
            r"\newcommand{\rate}{\ensuremath{\rate}}",
            "rate",
        ),
    ] {
        assert_eq!(
            translate_fragment(from, src).unwrap_err()[0].primary.text(),
            bad
        );
    }
}

#[test]
fn digits_and_hyphens_distinguish_aliases() {
    let typ = "#let a-2 = [Hill]\n#let a2 = [Vale]\n#a-2, #a2.";
    let tex = "\\newcommand{\\TsfGGBCNDC}{Hill}\n\\newcommand{\\TsfGGBDC}{Vale}\n\\TsfGGBCNDC{}, \\TsfGGBDC{}.";
    for (from, src, out) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
    for (from, src, bad) in [
        (Language::Typst, "#let a_b = [Tall]", "a_b"),
        (Language::Latex, r"\newcommand{\TsfGDC}{Tall}", "TsfGDC"),
    ] {
        assert_eq!(
            translate_fragment(from, src).unwrap_err()[0].primary.text(),
            bad
        );
    }
}

#[test]
fn explicit_values_stay_distinct_from_builtin_symbols() {
    let typ = "#let sum = $3$\n$#sum$";
    let tex = "\\newcommand{\\TsfGHDHFGN}{\\ensuremath{3}}\n$\\TsfGHDHFGN$";
    let bot = "#let bot = $1$\n$#bot$";
    let escaped = "\\newcommand{\\TsfGGCGPHE}{\\ensuremath{1}}\n$\\TsfGGCGPHE$";
    for (from, input, expected, shadowed) in [
        (Language::Typst, typ, tex, "$sum_i$"),
        (Language::Latex, tex, typ, r"$\sum_{i}$"),
        (Language::Typst, bot, escaped, "$bot$"),
        (Language::Latex, escaped, bot, r"$\bot$"),
    ] {
        assert_eq!(translate_fragment(from, input).unwrap().text(), expected);
        let err = translate_fragment(from, &format!("{input}\n{shadowed}")).unwrap_err();
        assert_eq!(err[0].code, "E_NAME_COLLISION");
    }
}

#[test]
fn images_respect_visible_declarations_in_both_directions() {
    let typ = "#let image = [Logo]\n";
    let tex = "\\newcommand{\\image}{Logo}\n";
    let image = r#"#image("logo.png")"#;
    let graphics = r"\includegraphics{logo.png}";
    for (from, declaration, call) in [
        (Language::Typst, typ, image),
        (Language::Latex, tex, graphics),
    ] {
        let errors = translate_fragment(from, &format!("{declaration}{call}")).unwrap_err();
        assert_eq!(errors[0].code, "E_NAME_COLLISION");
        assert_eq!(errors[0].primary.text(), call);
        assert_eq!(errors[0].related.as_ref().unwrap().span.text(), "image");
    }
    // The earlier call still denotes the built-in. The explicit later use
    // refers to the newly declared content.
    let typ = format!("{image}\n{typ}#image");
    let tex = format!("{graphics}\n{tex}\\image{{}}");
    for (from, src, out) in [(Language::Typst, &typ, &tex), (Language::Latex, &tex, &typ)] {
        assert_eq!(translate_fragment(from, src).unwrap().text(), out);
    }
}

/// A section-local alias can hide a built-in even when its command looks unrelated.
#[test]
fn qualified_names_report_the_original_spelling_when_shadowing_images() {
    let typ = "#let image = [Logo]\n#image(\"a.png\")";
    let tex = "\\newcommand{\\TsfLGPGOGFZGJGNGBGHGF}{Logo}\n\\includegraphics{a.png}";
    for (language, mut fragment, declared, call) in [
        (
            Language::Typst,
            typtwin_typst::read(typ).unwrap(),
            "image",
            r#"#image("a.png")"#,
        ),
        (
            Language::Latex,
            typtwin_latex::read(tex).unwrap(),
            "TsfLGPGOGFZGJGNGBGHGF",
            r"\includegraphics{a.png}",
        ),
    ] {
        let error = Scope::default()
            .resolve(
                &mut fragment.body,
                language,
                Module::Local("one"),
                Default::default(),
            )
            .unwrap_err();
        assert_eq!(error.code, "E_NAME_COLLISION");
        assert_eq!(error.primary.text(), call);
        assert_eq!(error.related.unwrap().span.text(), declared);
    }
}

#[test]
fn cases_report_the_shadowed_call_and_keep_aligned_displays_valid() {
    for (from, declaration, call, aligned) in [
        (
            Language::Typst,
            "#let cases = $2$",
            "cases(\n  a & b\n)",
            "$\n  x &= #cases\n$",
        ),
        (
            Language::Latex,
            r"\newcommand{\cases}{\ensuremath{2}}",
            "\\begin{cases}\n  a & b\n\\end{cases}",
            "\\[\\begin{aligned}\n  x &= \\cases\n\\end{aligned}\\]",
        ),
    ] {
        let src = format!("{declaration}\n{aligned}");
        translate_fragment(from, &src).unwrap();
        let errors = translate_fragment(from, &format!("{src}\n$z = {call}$")).unwrap_err();
        assert_eq!(errors[0].code, "E_NAME_COLLISION");
        assert_eq!(errors[0].primary.text(), call);
        assert_eq!(errors[0].related.as_ref().unwrap().span.text(), "cases");
    }
}

#[test]
fn a_named_value_stops_before_a_compact_minus_or_subscript() {
    let typ = "#let days = $14$\n$#(days)-1 = #(days)_i + #days^2$";
    let tex = "\\newcommand{\\days}{\\ensuremath{14}}\n$\\days-1 = \\days_{i} + \\days^{2}$";
    for (from, input, expected) in [(Language::Typst, typ, tex), (Language::Latex, tex, typ)] {
        let output = translate_fragment(from, input).unwrap();
        assert_eq!(output.text(), expected);
        assert!(output.warnings().is_empty());
    }
    let extra = translate_fragment(Language::Typst, "#let days = $14$\n$#(days)^2$").unwrap();
    assert_eq!(extra.warnings().len(), 1);
    assert_eq!(extra.warnings()[0].primary.text(), "(days)");
    for (from, source, name) in [
        (Language::Typst, "$#(missing)_i$", "missing"),
        (Language::Latex, r"$\missing_{i}$", "missing"),
        (Language::Typst, "$#days-1$", "days-1"),
    ] {
        let err = translate_fragment(from, source).unwrap_err();
        assert_eq!(err[0].code, "E_UNRESOLVED");
        assert_eq!(err[0].primary.text(), name);
    }
    assert!(translate_fragment(Language::Typst, "#let days = $14$\n$#(days+1)$").is_err());
}
