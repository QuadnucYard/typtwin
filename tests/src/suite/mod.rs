//! Load hand-authored documents and expose one independent check per direction.

mod diagnostic;
mod parse;

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

use typtwin::{
    FragmentOutput, Language, TranslationOptions, UnsupportedPolicy, translate_fragment,
    translate_fragment_with_options,
};

use self::diagnostic::Annotation;

/// Extracted source with a map back to physical fixture lines.
#[derive(Default)]
struct Buffer {
    /// Exact text after removing the fixture framing.
    text: String,
    /// Starting byte and one-based fixture line of each contribution.
    lines: Vec<(usize, usize)>,
}

impl Buffer {
    /// Resolve even a mismatch at EOF to the last contributing line.
    fn line(&self, byte: usize, fallback: usize) -> usize {
        let end = self.lines.partition_point(|&(start, _)| start <= byte);
        self.lines[..end].last().map_or(fallback, |&(_, line)| line)
    }
}

/// The two originals belong to the same section but have separate byte maps.
struct Case {
    /// File relative to the suite directory.
    path: PathBuf,
    /// Section header line for structural diagnostics.
    line: usize,
    /// Local identifier from the section header.
    id: String,
    /// Language determined by the file extension.
    from: Language,
    /// Authored source, excluding directives.
    input: Buffer,
    /// Hand-authored translation, absent only for a required rejection.
    target: Option<Buffer>,
    /// Expected source spelling after a declared normalization.
    returned: Option<Buffer>,
    /// Diagnostics expected only on the authored input.
    annotations: Vec<Annotation>,
    /// Skip the independent reverse trial and both return passes.
    oneway: bool,
    /// Omit bounded syntax only in the authored direction.
    drop: bool,
}

/// A filterable trial. Each call starts from its own authored buffer.
pub(super) struct Check {
    /// Stable name used by Cargo and nextest.
    pub name: String,
    /// Immutable originals shared by the two directions.
    case: Arc<Case>,
    /// Starting language for this trial.
    from: Language,
}

/// Discover and validate every case before selecting any trials.
pub(super) fn discover(root: &Path) -> Result<Vec<Check>, String> {
    let mut files = Vec::new();
    collect(root, &mut files).map_err(|err| format!("{}: {err}", root.display()))?;
    files.sort();
    let mut checks = Vec::new();
    let mut ids = BTreeSet::new();
    for file in files {
        let relative = file.strip_prefix(root).expect("discovered under root");
        let source =
            fs::read_to_string(&file).map_err(|err| format!("{}: {err}", relative.display()))?;
        let stem = relative.with_extension("");
        let module = stem
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("::");
        for case in parse::file(relative, &source)? {
            let id = format!("file::{module}::{}", case.id);
            if !ids.insert(id.clone()) {
                return Err(format!(
                    "{}:{}: duplicate case {id}",
                    relative.display(),
                    case.line
                ));
            }
            let case = Arc::new(case);
            for from in [case.from, case.from.other()] {
                let direction = match from {
                    Language::Typst => "typst_to_latex",
                    Language::Latex => "latex_to_typst",
                };
                checks.push(Check {
                    name: format!("{id}::{direction}"),
                    case: case.clone(),
                    from,
                });
                if case.oneway || case.target.is_none() {
                    break;
                }
            }
        }
    }
    if checks.is_empty() {
        return Err(format!("{}: no file fixtures", root.display()));
    }
    Ok(checks)
}

/// Stay within the suite and ignore unrelated files such as editor backups.
fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            collect(&path, files)?;
        } else if kind.is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("typ" | "tex")
            )
        {
            files.push(path);
        }
    }
    Ok(())
}

impl Check {
    /// Check the authored pair, the actual return trip and a stable third pass.
    pub fn run(&self) -> Result<(), String> {
        let case = &self.case;
        let Some(target) = &case.target else {
            let result = translate_fragment(self.from, &case.input.text);
            return match result {
                Err(errors) => case.diagnostics(&case.input, &case.annotations, &errors),
                Ok(_) => Err(format!(
                    "{}:{}: expected rejection {:?}, received a translation",
                    case.path.display(),
                    case.annotations[0].line,
                    case.annotations
                )),
            };
        };
        // Only the authored input can require normalization. Both the
        // independent reverse trial and subsequent passes must be clean.
        let canonical = case.returned.as_ref().unwrap_or(&case.input);
        let (input, expected, returned, annotations) = if self.from == case.from {
            (&case.input, target, canonical, case.annotations.as_slice())
        } else {
            (target, canonical, target, &[][..])
        };
        let first = case.translate(self.from, &input.text, input, annotations)?;
        case.compare("translation", expected, first.text())?;
        if !case.oneway {
            let back = case.translate(self.from.other(), first.text(), expected, &[])?;
            case.compare("return", returned, back.text())?;
            let again = case.translate(self.from, back.text(), returned, &[])?;
            case.compare("stability", expected, again.text())?;
        }
        Ok(())
    }
}

impl Case {
    /// Use only the public API. A fresh call cannot inherit another case's names.
    fn translate(
        &self,
        from: Language,
        text: &str,
        origin: &Buffer,
        warnings: &[Annotation],
    ) -> Result<FragmentOutput, String> {
        let result = if self.drop && !warnings.is_empty() {
            translate_fragment_with_options(
                from,
                text,
                TranslationOptions {
                    unsupported: UnsupportedPolicy::Drop,
                    ..TranslationOptions::default()
                },
            )
        } else {
            translate_fragment(from, text)
        };
        match result {
            Ok(output) => {
                self.diagnostics(origin, warnings, output.warnings())?;
                Ok(output)
            }
            Err(errors) => {
                self.diagnostics(origin, warnings, &errors)?;
                Err(format!(
                    "{}:{}: expected a translation",
                    self.path.display(),
                    self.line
                ))
            }
        }
    }

    /// Show the first differing byte even when it splits a multibyte character.
    fn compare(&self, pass: &str, expected: &Buffer, actual: &str) -> Result<(), String> {
        let wanted = &expected.text;
        if wanted == actual {
            return Ok(());
        }
        let offset = wanted
            .bytes()
            .zip(actual.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| wanted.len().min(actual.len()));
        Err(format!(
            "{}:{}: {pass} differs at byte {offset}\n- {wanted:?} <EOF>\n+ {actual:?} <EOF>",
            self.path.display(),
            expected.line(offset, self.line)
        ))
    }
}
