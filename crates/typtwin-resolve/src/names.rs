//! Encode and validate reversible declaration names for each file role.

use typtwin_model::{Binding, Language, TranslationOptions, Unary, reserved_latex};

/// Decode LaTeX once, then require canonical re-encoding. This also rejects
/// a local control word copied into a file with a different stem.
pub(super) fn binding(
    language: Language,
    spelling: &str,
    local: Option<&str>,
    options: TranslationOptions,
) -> Option<Binding> {
    let typst = match language {
        Language::Typst => spelling.to_owned(),
        Language::Latex => {
            if let Some(code) = spelling.strip_prefix("TsfG") {
                decode(code)?
            } else if let Some(code) = spelling.strip_prefix("TsfL") {
                let (stem, name) = code.split_once('Z')?;
                if decode(stem)? != local? {
                    return None;
                }
                decode(name)?
            } else {
                spelling.to_owned()
            }
        }
    };
    if !typst.starts_with(|c: char| c.is_ascii_alphabetic())
        || !typst
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || typst == "frac"
    {
        return None;
    }
    let latex = if let Some(stem) = local {
        format!("TsfL{}Z{}", encode(stem), encode(&typst))
    } else if !typst.bytes().all(|b| b.is_ascii_alphabetic())
        || typst.len() == 1
        || typst.starts_with("Tsf")
        || reserved_latex(&typst)
        || (options.latex_compat && Unary::named(&typst).is_some())
    {
        format!("TsfG{}", encode(&typst))
    } else {
        typst.clone()
    };
    if language == Language::Latex && spelling != latex {
        return None;
    }
    Some(Binding {
        module: local.unwrap_or_default().into(),
        typst,
        latex,
    })
}

/// Two letters per byte leave Z available as a module separator.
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
            let symbol =
                binding(Language::Typst, name, None, TranslationOptions::default()).unwrap();
            assert_eq!(
                binding(
                    Language::Latex,
                    &symbol.latex,
                    None,
                    TranslationOptions::default()
                ),
                Some(symbol)
            );
        }
        assert_eq!(
            binding(Language::Typst, "k", None, TranslationOptions::default())
                .unwrap()
                .latex,
            "TsfGGL"
        );
        for bad in ["k", "section", "TsfG", "TsfGZ", "TsfGG", "TsfGGBGC"] {
            assert!(
                binding(Language::Latex, bad, None, TranslationOptions::default()).is_none(),
                "{bad}"
            );
        }
    }

    #[test]
    fn local_spellings_belong_to_one_module() {
        let local = binding(
            Language::Typst,
            "k",
            Some("one"),
            TranslationOptions::default(),
        )
        .unwrap();
        assert_eq!(local.latex, "TsfLGPGOGFZGL");
        assert!(
            binding(
                Language::Latex,
                &local.latex,
                Some("two"),
                TranslationOptions::default()
            )
            .is_none()
        );
        assert_eq!(
            binding(
                Language::Latex,
                &local.latex,
                Some("one"),
                TranslationOptions::default()
            ),
            Some(local)
        );
    }
}
