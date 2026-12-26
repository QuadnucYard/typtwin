//! Convert complete document fragments in memory and check each result independently.

#[cfg(feature = "project")]
mod project;
#[cfg(test)]
mod tests;

#[cfg(feature = "project")]
pub use project::{Batch, Project};
use typtwin_latex as latex;
pub use typtwin_model::{
    Diagnostic, Language, Related, Severity, Span, TranslationOptions, TypstFractionStyle,
    UnsupportedPolicy,
};
use typtwin_model::{Emission, Fragment};
use typtwin_resolve::{Module, Scope};
use typtwin_typst as typst;
use typtwin_verify::{compare, coverage};

/// Blocking diagnostics, without any partial translation.
pub type Diagnostics = Vec<Diagnostic>;

/// A translation released only after parsing and verifying the generated text.
#[derive(Debug)]
pub struct FragmentOutput {
    /// UTF-8 source, retaining the input's outer whitespace and final newline.
    text: String,
    /// Located warnings for the authored input, empty for exact conversions.
    warnings: Vec<Diagnostic>,
}

impl FragmentOutput {
    /// Borrow the verified target text without adding a terminator.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Return all warnings in input order.
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }
}

/// Convert a fragment with the default strict policy.
///
/// # Errors
///
/// Returns located diagnostics for unsupported, malformed or unverifiable input.
pub fn translate_fragment(from: Language, source: &str) -> Result<FragmentOutput, Diagnostics> {
    translate_fragment_with_options(from, source, TranslationOptions::default())
}

/// Convert with explicit options and verify the retained contents.
///
/// # Errors
///
/// Malformed syntax, uncertain boundaries and verification failures always
/// block output, even with [UnsupportedPolicy::Drop].
pub fn translate_fragment_with_options(
    from: Language,
    source: &str,
    options: TranslationOptions,
) -> Result<FragmentOutput, Diagnostics> {
    translate(from, source, options, Module::Standalone).map_err(|error| vec![error])
}

/// Read the target strictly so omissions cannot hide an emission defect.
fn translate(
    from: Language,
    source: &str,
    options: TranslationOptions,
    module: Module<'_>,
) -> Result<FragmentOutput, Diagnostic> {
    let input = read(from, source, options, module)?;
    let mut emitted = match from {
        Language::Typst => latex::write(&input, options),
        Language::Latex => typst::write(&input, options.typst_fraction_style),
    };
    let target = read(
        from.other(),
        &emitted.text,
        TranslationOptions {
            unsupported: UnsupportedPolicy::Error,
            ..options
        },
        module,
    )
    .map_err(|e| readback_error(&input, &emitted, &e))?;
    compare(&input, &target)?;
    if from == Language::Typst {
        emitted.warnings.extend(typst::normalizations(
            &input.body,
            options.typst_fraction_style,
        ));
        emitted
            .warnings
            .sort_by_key(|warning| warning.primary.range().start);
    }

    Ok(FragmentOutput {
        text: emitted.text,
        warnings: emitted.warnings,
    })
}

/// Require a gapless partition of the original snapshot before using it.
fn read(
    language: Language,
    text: &str,
    options: TranslationOptions,
    module: Module<'_>,
) -> Result<Fragment, Diagnostic> {
    let mut fragment = match language {
        Language::Typst => typst::read_with_policy(text, options.unsupported)?,
        Language::Latex => latex::read_with_options(text, options)?,
    };
    coverage(&fragment)?;
    typtwin_resolve::check_labels(&fragment.body)?;
    Scope::default().resolve(&mut fragment.body, language, module, options)?;
    Ok(fragment)
}

/// A generated delimiter can change offsets. Report its source owner instead.
fn readback_error(input: &Fragment, emitted: &Emission, error: &Diagnostic) -> Diagnostic {
    // A run of LaTeX letters can form one unsupported Typst identifier.
    // Attribute the whole token only if all its bytes came from adjacent
    // source spans. Generated syntax still needs the enclosing owner.
    if error.code == "E_UNSUPPORTED"
        && let Some(span) = emitted.joined_origin(&error.primary)
    {
        return span.error(
            "E_UNSUPPORTED",
            "adjacent terms form an unsupported token in the other language",
            "separate the terms or choose a supported spelling",
        );
    }
    emitted
        .origin(error.primary.range().start)
        .unwrap_or(&input.source)
        .error(
            "E_TARGET_PARSE",
            "generated source could not be read back",
            "report the affected construct",
        )
}
