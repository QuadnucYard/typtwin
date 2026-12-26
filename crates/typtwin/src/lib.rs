//! Convert complete document fragments in memory and check each result independently.

#[cfg(feature = "project")]
mod project;
#[cfg(test)]
mod tests;

#[cfg(feature = "project")]
pub use project::{Batch, Project, Reference, Target};
use typtwin_latex as latex;
pub use typtwin_model::{
    Diagnostic, Language, Related, Severity, Span, TranslationOptions, TypstFractionStyle,
    UnsupportedPolicy,
};
use typtwin_model::{Emission, Fragment, Rules};
#[cfg(feature = "project")]
use typtwin_project::validate_definitions;
use typtwin_resolve::{Module, Scope};
use typtwin_typst as typst;
use typtwin_verify::{compare, coverage, imports};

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
    translate(
        from,
        source,
        Rules {
            options,
            ..Rules::default()
        },
        Module::Standalone,
        None,
        &mut Scopes::default(),
    )
    .map(|(output, _)| output)
    .map_err(|error| vec![error])
}

/// Independent visibility on the two sides of one verified translation.
#[derive(Clone, Default)]
struct Scopes {
    /// Declarations read from authored buffers.
    authored: Scope,
    /// Declarations recovered only by reading generated buffers.
    generated: Scope,
}

/// Parse and check the entire source before emission. The target reader gets
/// only generated text, so it cannot inherit the writer's intended structure.
fn translate(
    from: Language,
    source: &str,
    rules: Rules<'_>,
    module: Module<'_>,
    import: Option<&str>,
    scopes: &mut Scopes,
) -> Result<(FragmentOutput, Fragment), Diagnostic> {
    let mut input = read(from, source, rules, import.is_some())?;
    #[cfg(feature = "project")]
    if matches!(module, Module::Shared(_)) {
        validate_definitions(&input)?;
    }
    if from == Language::Typst {
        let start = input.header.as_ref().map_or(0, |header| header.range().end);
        let expected = import.map(|path| typst::prefix(path, &source[start..]));
        imports(&input, expected.as_deref())?;
    }
    scopes
        .authored
        .resolve(&mut input.body, from, module, rules)?;
    if matches!(module, Module::Shared(_)) {
        for template in rules.templates {
            if !scopes.authored.has_template(&template.name) {
                return Err(input.source.at(0).error(
                    "E_TEMPLATE",
                    "missing configured helper declaration",
                    "restore the exact declaration or update the template mapping",
                ));
            }
        }
    }
    let (language, mut emitted) = match from {
        Language::Typst => (Language::Latex, latex::write(&input, rules.options)),
        Language::Latex => (
            Language::Typst,
            typst::write(&input, import, rules.options.typst_fraction_style),
        ),
    };
    let mut target = read(
        language,
        &emitted.text,
        Rules {
            options: TranslationOptions {
                unsupported: UnsupportedPolicy::Error,
                ..rules.options
            },
            ..rules
        },
        import.is_some(),
    )
    .map_err(|error| readback_error(&input, &emitted, &error))?;
    // Resolve afresh so copied binding identities cannot mask a changed use.
    scopes
        .generated
        .resolve(&mut target.body, language, module, rules)
        .map_err(|error| readback_error(&input, &emitted, &error))?;
    // A dropped prefix is safe only if the actual LaTeX body determines
    // exactly those bytes, including the header terminator.
    let (typ, tex) = match from {
        Language::Typst => (&input, &target),
        Language::Latex => (&target, &input),
    };
    let expected = import.map(|path| typst::prefix(path, tex.source.text()));
    imports(typ, expected.as_deref()).map_err(|error| {
        if from == Language::Typst {
            error
        } else {
            input.source.at(0).error(
                "E_IMPORT",
                "cannot recover import header",
                "supply a nonempty fragment body",
            )
        }
    })?;
    compare(&input, &target)?;
    if from == Language::Typst {
        emitted.warnings.extend(typst::normalizations(
            &input.body,
            rules.options.typst_fraction_style,
        ));
        emitted
            .warnings
            .sort_by_key(|warning| warning.primary.range().start);
    }

    Ok((
        FragmentOutput {
            text: emitted.text,
            warnings: emitted.warnings,
        },
        input,
    ))
}

/// Verify that the reader covered the complete snapshot on either pass.
fn read(
    language: Language,
    text: &str,
    rules: Rules<'_>,
    shared: bool,
) -> Result<Fragment, Diagnostic> {
    let fragment = match language {
        Language::Typst => typst::read_selected(text, rules, shared)?,
        Language::Latex => latex::read_with_rules(text, rules)?,
    };
    coverage(&fragment)?;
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
