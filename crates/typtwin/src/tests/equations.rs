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
fn alternate_delimiters_warn_at_the_authored_formula() {
    let output = translate_fragment(Latex, r"π \(x\)").unwrap();
    assert_eq!(output.text(), "π $x$");
    assert_eq!(output.warnings()[0].primary.range(), 3..8);
    assert!(translate_fragment(Latex, r"\(x\]").is_err());
}
