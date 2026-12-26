//! Browser access to the verified fragment API without project or file I/O.

#[cfg(test)]
mod tests;

use serde::{Serialize, Serializer, ser::Error};
use typtwin::{
    Diagnostic, Language, TranslationOptions, TypstFractionStyle, UnsupportedPolicy,
    translate_fragment_with_options,
};
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};

/// Describe the serialized values at the package boundary. The native tests
/// exercise both shapes and check that no output accompanies a failure.
#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export type Language = "typst" | "latex";
export type FractionStyle = "auto" | "frac" | "slash";

/** Half-open UTF-16 ranges in the original source string. */
export interface Diagnostic {
    from: number;
    to: number;
    related?: { from: number; to: number };
    code: string;
    message: string;
    help: string;
}

export type ConversionResult =
    | { ok: true; text: string; warnings: Diagnostic[] }
    | { ok: false; errors: Diagnostic[] };
"#;

/// Convert one editor buffer with the selected fraction spelling and loss policy.
/// The optional fifth argument selects LaTeX template macros. Omitting it
/// preserves the paired delimiters used by existing four-argument callers.
///
/// The returned object has `ok: true`, `text` and `warnings` on success or
/// `ok: false` and `errors` if conversion failed. All locations are half-open
/// UTF-16 offsets into the supplied source string.
///
/// # Errors
///
/// Throws a JavaScript exception if `from` is neither `typst` nor `latex`,
/// `fraction_style` is outside `auto`, `frac` and `slash`, or serialization fails.
#[wasm_bindgen(unchecked_return_type = "ConversionResult")]
pub fn convert(
    #[wasm_bindgen(unchecked_param_type = "Language")] from: &str,
    source: &str,
    #[wasm_bindgen(unchecked_param_type = "FractionStyle")] fraction_style: &str,
    drop_unsupported: bool,
    latex_compat: Option<bool>,
) -> Result<JsValue, JsValue> {
    Ok(reply(
        from,
        source,
        fraction_style,
        drop_unsupported,
        latex_compat.unwrap_or_default(),
        &serde_wasm_bindgen::Serializer::new(),
    )?)
}

/// Serialize while the verified fragment still owns its output buffer.
/// Keeping the serializer as a parameter lets native tests check the same fields.
fn reply<S: Serializer>(
    from: &str,
    source: &str,
    fraction_style: &str,
    drop_unsupported: bool,
    latex_compat: bool,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let language = match from {
        "typst" => Language::Typst,
        "latex" => Language::Latex,
        _ => return Err(S::Error::custom("expected typst or latex")),
    };
    let typst_fraction_style = match fraction_style {
        "auto" => TypstFractionStyle::Auto,
        "frac" => TypstFractionStyle::Frac,
        "slash" => TypstFractionStyle::Slash,
        _ => return Err(S::Error::custom("expected auto, frac or slash")),
    };
    let options = TranslationOptions {
        latex_compat,
        typst_fraction_style,
        unsupported: if drop_unsupported {
            UnsupportedPolicy::Drop
        } else {
            UnsupportedPolicy::Error
        },
    };
    match translate_fragment_with_options(language, source, options) {
        Ok(output) => Success {
            ok: true,
            text: output.text(),
            warnings: reports(source, output.warnings()),
        }
        .serialize(serializer),
        Err(errors) => Failure {
            ok: false,
            errors: reports(source, &errors),
        }
        .serialize(serializer),
    }
}

/// The browser can display verified output even when spelling changes on return.
#[derive(Serialize)]
struct Success<'a> {
    /// Always true for this response.
    ok: bool,
    /// Exact verified target, including its final newline state.
    text: &'a str,
    /// Normalizations anchored in the input.
    warnings: Vec<Report>,
}

/// Blocking diagnostics never carry a partial translation.
#[derive(Serialize)]
struct Failure {
    /// Always false for this response.
    ok: bool,
    /// Reasons the editor must withhold the target.
    errors: Vec<Report>,
}

/// A standalone diagnostic stripped of the source snapshot and file metadata.
#[derive(Serialize)]
struct Report {
    /// Stable classification from the converter.
    code: &'static str,
    /// Description of the problem or normalization.
    message: &'static str,
    /// Suggested correction to the source.
    help: &'static str,
    /// Inclusive start of the primary range.
    from: usize,
    /// Exclusive end of the primary range.
    to: usize,
    /// First declaration when the problem is a duplicate.
    #[serde(skip_serializing_if = "Option::is_none")]
    related: Option<Selection>,
}

/// An additional range in the same editor buffer.
#[derive(Serialize)]
struct Selection {
    /// Inclusive start of the declaration.
    from: usize,
    /// Exclusive end of the declaration.
    to: usize,
}

/// Convert the library's checked UTF-8 boundaries to JavaScript string indices.
fn reports(source: &str, diagnostics: &[Diagnostic]) -> Vec<Report> {
    let mut reports: Vec<_> = diagnostics
        .iter()
        .map(|diagnostic| {
            let primary = diagnostic.primary.range();
            Report {
                code: diagnostic.code,
                message: diagnostic.message,
                help: diagnostic.help,
                from: primary.start,
                to: primary.end,
                related: diagnostic.related.as_ref().map(|first| Selection {
                    from: first.span.range().start,
                    to: first.span.range().end,
                }),
            }
        })
        .collect();

    // Nested warnings can overlap, and related declarations precede the
    // primary range. Visit endpoints in byte order to scan each prefix once
    // without rearranging the diagnostics that the editor will display.
    let mut endpoints = Vec::new();
    for report in &mut reports {
        endpoints.extend([&mut report.from, &mut report.to]);
        if let Some(first) = &mut report.related {
            endpoints.extend([&mut first.from, &mut first.to]);
        }
    }
    endpoints.sort_unstable_by_key(|offset| **offset);
    let mut byte = 0;
    let mut utf16 = 0;
    for offset in endpoints {
        utf16 += source[byte..*offset].encode_utf16().count();
        byte = *offset;
        *offset = utf16;
    }
    reports
}
