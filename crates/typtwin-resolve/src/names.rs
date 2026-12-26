//! Canonical, reversible names for standalone declarations.

use typtwin_model::{Binding, Language, Unary, reserved_latex};

/// Require canonical re-encoding on input. An alternate spelling would
/// otherwise let the LaTeX reader assign two identities to one Typst name.
pub(super) fn binding(language: Language, spelling: &str, latex_compat: bool) -> Option<Binding> {
    let typst = match (language, spelling.strip_prefix("TsfG")) {
        (Language::Latex, Some(code)) => decode(code)?,
        _ => spelling.to_owned(),
    };
    if !typst.starts_with(|c: char| c.is_ascii_alphabetic())
        || !typst
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || typst == "frac"
    {
        return None;
    }
    let latex = if !typst.bytes().all(|b| b.is_ascii_alphabetic())
        || typst.len() == 1
        || typst.starts_with("Tsf")
        || reserved_latex(&typst)
        || (latex_compat && Unary::named(&typst).is_some())
    {
        format!("TsfG{}", encode(&typst))
    } else {
        typst.clone()
    };
    if language == Language::Latex && spelling != latex {
        return None;
    }
    Some(Binding { typst, latex })
}

/// Two letters per byte keep digits and hyphens inside one control word.
fn encode(text: &str) -> String {
    text.bytes()
        .flat_map(|b| [char::from(b'A' + (b >> 4)), char::from(b'A' + (b & 15))])
        .collect()
}

/// Accept only complete pairs in the encoding alphabet.
fn decode(code: &str) -> Option<String> {
    let (pairs, tail) = code.as_bytes().as_chunks::<2>();
    if !tail.is_empty() || !code.bytes().all(|b| (b'A'..=b'P').contains(&b)) {
        return None;
    }
    String::from_utf8(
        pairs
            .iter()
            .map(|[hi, lo]| ((hi - b'A') << 4) | (lo - b'A'))
            .collect(),
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_is_unique_and_reversible() {
        for name in ["k", "count", "section", "TsfGGL", "a-2", "a2"] {
            let symbol = binding(Language::Typst, name, false).unwrap();
            assert_eq!(binding(Language::Latex, &symbol.latex, false), Some(symbol));
        }
        assert_eq!(
            binding(Language::Typst, "k", false).unwrap().latex,
            "TsfGGL"
        );
        for bad in ["k", "section", "TsfG", "TsfGZ", "TsfGG", "TsfGGBGC"] {
            assert!(binding(Language::Latex, bad, false).is_none(), "{bad}");
        }
    }
}
