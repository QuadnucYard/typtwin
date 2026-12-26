//! Choose the source language before opening the selected fragment.

use std::{io, path::Path};

use typtwin::{Language, TranslationOptions, UnsupportedPolicy, translate_fragment_with_options};

use crate::{
    args::{Convert, FractionStyle, Unsupported},
    diagnostic::{Failure, warnings},
    input, output, project,
};

/// Convert a single input, keeping diagnostics separate from translated bytes.
pub(crate) fn run(args: Convert) -> Result<(), Failure> {
    let requested = args.from.map(Language::from);
    // The project export command can inherit an unrelated pipe. Keep
    // `--out DIR` distinct from `-o FILE` until the input is selected.
    // An explicit file (including `-`) always selects a fragment.
    let export = args.out.as_deref().is_some_and(|p| p != Path::new("-"));
    let destination = args.output.as_deref().or(args.out.as_deref());
    let default = Path::new("typtwin.toml");
    let mut config = args.config.as_deref();
    if args.file.is_none()
        && config.is_none()
        && requested.is_some()
        && (export || !input::redirected()?)
        && default
            .try_exists()
            .map_err(|err| Failure::io(default, err))?
    {
        config = Some(default);
    }
    if let Some(config) = config {
        if args.latex_compat
            || !matches!(args.unsupported, Unsupported::Error)
            || !matches!(args.typst_fraction_style, FractionStyle::Auto)
        {
            return Err(Failure::invalid(
                "use manifest settings for project conversion",
            ));
        }
        let from =
            requested.ok_or_else(|| Failure::invalid("project conversion requires --from"))?;
        return project::run(config, from, destination.filter(|p| *p != Path::new("-")));
    }
    let (path, from, text) = match args.file.as_deref() {
        Some(path) if path != Path::new("-") => {
            let from = language(path, requested)?;
            (path, from, input::file(path)?)
        }
        _ => {
            // Reject an incomplete invocation before blocking on a terminal.
            let from = requested.ok_or_else(|| Failure::invalid("stdin requires --from"))?;
            let path = Path::new("<stdin>");
            (path, from, input::read(path, io::stdin().lock())?)
        }
    };
    let options = TranslationOptions {
        typst_fraction_style: args.typst_fraction_style.into(),
        latex_compat: args.latex_compat,
        unsupported: match args.unsupported {
            Unsupported::Error => UnsupportedPolicy::Error,
            Unsupported::Drop => UnsupportedPolicy::Drop,
        },
    };
    let output = translate_fragment_with_options(from, &text, options)
        .map_err(|errors| Failure::diagnostics(&errors, |_| (path.to_owned(), &text)))?;
    warnings(path, &text, output.warnings())?;
    output::write(destination, output.text().as_bytes())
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
