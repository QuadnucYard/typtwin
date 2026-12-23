//! Choose the source language before opening the selected fragment.

use std::path::Path;

use typtwin::{Language, TranslationOptions, UnsupportedPolicy, translate_fragment_with_options};

use crate::{
    args::{Convert, Unsupported},
    diagnostic::{Failure, warnings},
    input,
    output::stdout,
};

/// Convert a single input, keeping diagnostics separate from translated bytes.
pub(crate) fn run(args: Convert) -> Result<(), Failure> {
    let path = args.file.as_path();
    let from = language(path, args.from.map(Language::from))?;
    let text = input::file(path)?;
    let mut options = TranslationOptions::default();
    if matches!(args.unsupported, Unsupported::Drop) {
        options.unsupported = UnsupportedPolicy::Drop;
    }
    let output = translate_fragment_with_options(from, &text, options)
        .map_err(|errors| Failure::diagnostics(path, &text, &errors))?;
    warnings(path, &text, output.warnings())?;
    stdout(output.text().as_bytes())
}

/// An explicit direction can disambiguate an unfamiliar suffix. Refuse
/// contradictory inputs before reading a file in the wrong language.
fn language(path: &Path, requested: Option<Language>) -> Result<Language, Failure> {
    let inferred = match path.extension().and_then(|ext| ext.to_str()) {
        Some("typ") => Some(Language::Typst),
        Some("tex") => Some(Language::Latex),
        _ => None,
    };
    if let (Some(a), Some(b)) = (requested, inferred)
        && a != b
    {
        return Err(Failure::invalid("--from contradicts the file extension"));
    }
    requested
        .or(inferred)
        .ok_or_else(|| Failure::invalid("expected a .typ or .tex file or --from"))
}
