//! Visibility and reversible names for declared content and math.

use crate::{Language, translate_fragment};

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
