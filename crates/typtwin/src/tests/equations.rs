//! Check independent equation spellings and structural failures.

use crate::{
    Language::{Latex, Typst},
    compare, latex, translate_fragment, typst,
};

#[test]
fn a_changed_term_or_gap_fails_readback() {
    let source = typst::read("$x + 2$").unwrap();
    for spelling in ["$x + 3$", "$x+ 2$"] {
        let target = latex::read(spelling).unwrap();
        assert_eq!(compare(&source, &target).unwrap_err().code, "E_CHANGED");
    }
}

#[test]
fn literals_keep_their_boundaries() {
    let typ = "$1.25+01.20=2.45$ and $-$, $+$, $=$, $x +$, $= y$.";
    let tex = "$1.25+01.20=2.45$ and $-$, $+$, $=$, $x +$, $= y$.";
    for (from, source, target, broken) in [(Typst, typ, tex, "$x"), (Latex, tex, typ, "$x")] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn compact_symbols_cannot_capture_the_next_letter() {
    for (typ, tex) in [
        ("$a<=b_i$", r"$a\leq{}b_{i}$"),
        ("$x!=f(y)$", r"$x\neq{}f(y)$"),
        ("$a<=2$", r"$a\leq2$"),
        ("$a<= b$", r"$a\leq b$"),
    ] {
        for (from, input, expected) in [(Typst, typ, tex), (Latex, tex, typ)] {
            let output = translate_fragment(from, input).unwrap();
            assert_eq!(output.text(), expected);
            assert!(output.warnings().is_empty());
        }
    }
    for input in [r"$a\leqb$", r"$a\leq{}2$", r"$a\leq{b}$", r"$a\leq{}$"] {
        assert!(translate_fragment(Latex, input).is_err(), "{input}");
    }
}

#[test]
fn punctuation_needs_no_operands() {
    for source in ["$*$", "$!$", "$;$", "$x*y$", "$x!$", "$a;b$", "$+ = -$"] {
        for from in [Typst, Latex] {
            let result = translate_fragment(from, source).unwrap();
            assert_eq!(result.text(), source);
            assert!(result.warnings().is_empty());
        }
    }
}

#[test]
fn displays_keep_their_boundaries() {
    let typ = "$ x = -01.50 $";
    let tex = "\\[x = -01.50\\]";
    for (from, source, target, broken) in [(Typst, typ, tex, "$ x$"), (Latex, tex, typ, "\\[x\\)")]
    {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn symbols_keep_their_boundaries() {
    let typ = "$alpha + beta = pi$ and $sum$ and $sin x$";
    let tex = "$\\alpha + \\beta = \\pi$ and $\\sum$ and $\\sin x$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$missingname$"),
        (Latex, tex, typ, "$\\missingname$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn relations_keep_their_boundaries() {
    let typ = "$arrow.r != subset.eq$";
    let tex = "$\\rightarrow \\neq \\subseteq$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$arrow.r.unknown$"),
        (Latex, tex, typ, "$\\subseteqx$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn fences_keep_their_boundaries() {
    let typ = "$f(x) + [a + b] = {y}$";
    let tex = "$f(x) + [a + b] = \\{y\\}$";
    for (from, source, target, broken) in [(Typst, typ, tex, "$(x]$"), (Latex, tex, typ, "$[x)$")] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn fractions_keep_their_boundaries() {
    let typ = "$frac(1.25 + x, frac(y, z + 2))$";
    let tex = "$\\frac{1.25 + x}{\\frac{y}{z + 2}}$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$frac(x)$"),
        (Latex, tex, typ, "$\\frac{x}$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn slash_keep_their_boundaries() {
    let typ = "$1.25 / 2.5$";
    let tex = "$\\frac{1.25}{2.5}$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$1 /$"),
        (Latex, tex, typ, "$\\frac{}{1}$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn scripts_keep_their_boundaries() {
    let typ = "$x_i^(1.5 + n) + y^2 + z_0.25$";
    let tex = "$x_{i}^{1.5 + n} + y^{2} + z_{0.25}$";
    for (from, source, target, broken) in [(Typst, typ, tex, "$x^$"), (Latex, tex, typ, "$x_{}$")] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn roots_keep_their_boundaries() {
    let typ = "$sqrt(1.5 + x^2)$";
    let tex = "$\\sqrt{1.5 + x^{2}}$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$sqrt(x, y)$"),
        (Latex, tex, typ, "$\\sqrt{}$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn text_keep_their_boundaries() {
    let typ = "$op(\"net-cost\") + \"high\"$";
    let tex = "$\\operatorname{net-cost} + \\text{high}$";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$op(1)$"),
        (Latex, tex, typ, "$\\text{}$"),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn aligned_keep_their_boundaries() {
    let typ = "$\n  a &= b \\\n  c &= d\n$";
    let tex = "\\[\\begin{aligned}\n  a &= b \\\\\n  c &= d\n\\end{aligned}\\]";
    for (from, source, target, broken) in [
        (Typst, typ, tex, "$\n a &= b \\\n$"),
        (
            Latex,
            tex,
            typ,
            "\\[\\begin{aligned}\n x &\n\\end{aligned}\\]",
        ),
    ] {
        let output = translate_fragment(from, source).unwrap();
        assert_eq!(output.text(), target);
        assert!(output.warnings().is_empty());
        assert!(translate_fragment(from, broken).is_err(), "{broken}");
    }
}

#[test]
fn alternate_delimiters_warn_at_the_authored_formula() {
    let output = translate_fragment(Latex, r"π \(x\)").unwrap();
    assert_eq!(output.text(), "π $x$");
    assert_eq!(output.warnings()[0].primary.range(), 3..8);
    assert!(translate_fragment(Latex, r"\(x\]").is_err());
}

#[test]
fn reversing_fraction_slots_changes_the_equation() {
    let source = typst::read("$frac(1, 2)$").unwrap();
    let swapped = latex::read(r"$\frac{2}{1}$").unwrap();
    assert!(compare(&source, &swapped).is_err());
}

#[test]
fn style_is_selected_per_fraction() {
    use crate::{TranslationOptions, TypstFractionStyle, translate_fragment_with_options};
    for (style, expected) in [
        (TypstFractionStyle::Auto, "$frac(x + y, z)$"),
        (TypstFractionStyle::Slash, "$(x + y) / z$"),
        (TypstFractionStyle::Frac, "$frac(x + y, z)$"),
    ] {
        let options = TranslationOptions {
            typst_fraction_style: style,
            ..TranslationOptions::default()
        };
        let out = translate_fragment_with_options(Latex, r"$\frac{x + y}{z}$", options).unwrap();
        assert_eq!(out.text(), expected);
        let back = translate_fragment_with_options(Typst, expected, options).unwrap();
        assert!(back.warnings().is_empty());
    }
}

#[test]
fn missing_denominator_points_to_closing_dollar() {
    let errors = translate_fragment(Latex, r"$\frac{x}$").unwrap_err();
    assert_eq!(errors[0].code, "E_ARITY");
    assert_eq!(errors[0].primary.range(), 9..10);
}

#[test]
fn excessive_argument_depth_is_diagnosed_in_the_authored_input() {
    for (from, open, close) in [(Typst, "frac(", ", 2)"), (Latex, r"\frac{", "}{2}")] {
        let input = format!("${}1{}$", open.repeat(65), close.repeat(65));
        let error = translate_fragment(from, &input).unwrap_err();
        assert_eq!(error[0].code, "E_UNSUPPORTED");
        assert_eq!(error[0].primary.range().start, 1 + 64 * open.len());
    }
}

#[test]
fn scripts_preserve_marker_order_and_complete_literal_groups() {
    let typ = "$x_12^2 / y^3_i$";
    let tex = r"$\frac{x_{12}^{2}}{y^{3}_{i}}$";
    for (from, input, expected) in [(Typst, typ, tex), (Latex, tex, typ)] {
        assert_eq!(translate_fragment(from, input).unwrap().text(), expected);
    }
    let source = typst::read("$x_12^2$").unwrap();
    for (tex, at) in [
        ("$x^{2}_{12}$", "_"),
        ("$x_{1}^{2}$", "12"),
        ("$y_{12}^{2}$", "x"),
    ] {
        let other = latex::read(tex).unwrap();
        assert_eq!(compare(&source, &other).unwrap_err().primary.text(), at);
    }
}

#[test]
fn alignment_boundaries_are_verified_separately_from_cell_text() {
    let original = typst::read("$\n  x &= 1 \\\n  y &= 2\n$").unwrap();
    let altered =
        latex::read("\\[\\begin{aligned}\n  x =& 1 \\\\\n  y &= 2\n\\end{aligned}\\]").unwrap();
    assert!(compare(&original, &altered).is_err());
}
