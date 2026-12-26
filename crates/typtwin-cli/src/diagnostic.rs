//! Render diagnostics against the input buffers used for conversion.

use std::{
    borrow::Cow,
    collections::BTreeMap,
    fmt::Display,
    io::{self, IsTerminal},
    ops::Range,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::LazyLock,
};

use codespan_reporting::{
    diagnostic::{Diagnostic as Report, Label},
    files::SimpleFiles,
    term::{
        Config, emit_to_write_style,
        termcolor::{Buffer, BufferWriter, ColorChoice},
    },
};
use typtwin::{Diagnostic, Severity, Span};

/// Let termcolor honor NO_COLOR and terminal capabilities only on a TTY.
/// Use the same writer to allocate and print platform-specific buffers.
static STDERR: LazyLock<BufferWriter> = LazyLock::new(|| {
    BufferWriter::stderr(if io::stderr().is_terminal() {
        ColorChoice::Auto
    } else {
        ColorChoice::Never
    })
});

/// A command failure ready to print after the input buffers go out of scope.
#[derive(Debug)]
pub(crate) struct Failure {
    /// Invalid input uses 2. Failed reads and writes use 3.
    status: ExitCode,
    /// All reports in input order, including their line terminators.
    reports: Buffer,
}

impl Failure {
    /// Refuse an invalid invocation or path without inventing a source span.
    pub fn invalid(message: impl Display) -> Self {
        Self::unlocated(2, message)
    }

    /// Identify the stream or path involved in an I/O failure.
    pub fn io(path: &Path, error: io::Error) -> Self {
        Self::unlocated(3, format_args!("{}: {error}", path.display()))
    }

    /// Use the same error heading for command failures without source text.
    fn unlocated(status: u8, message: impl Display) -> Self {
        let mut reports = STDERR.buffer();
        emit(
            &mut reports,
            &SimpleFiles::new(),
            &Report::error().with_message(single_line(message)),
        );
        Self {
            status: ExitCode::from(status),
            reports,
        }
    }

    /// Mark the end of the valid prefix without decoding any invalid bytes.
    pub fn encoding(path: &Path, prefix: &str) -> Self {
        let mut files = SimpleFiles::new();
        let file = files.add(single_line(path.display()), display_source(prefix));
        let end = prefix.len();
        let report = Report::error()
            .with_code("E_UTF8")
            .with_message(format!("invalid UTF-8 at byte {end}"))
            .with_label(Label::primary(file, end..end))
            .with_note("help: supply UTF-8 text");
        let mut reports = STDERR.buffer();
        emit(&mut reports, &files, &report);
        Self {
            status: ExitCode::from(2),
            reports,
        }
    }

    /// Resolve each library path against the inputs of the failed operation.
    pub fn diagnostics<'a>(
        errors: &[Diagnostic],
        source: impl Fn(Option<&str>) -> (PathBuf, &'a str),
    ) -> Self {
        Self {
            status: ExitCode::from(2),
            reports: render(errors, source),
        }
    }

    /// Preserve the original failure status even if stderr is unavailable.
    pub fn report(self) -> ExitCode {
        let _ = STDERR.print(&self.reports);
        self.status
    }
}

/// Report normalizations before releasing any translated bytes to stdout.
pub(crate) fn warnings(path: &Path, text: &str, warnings: &[Diagnostic]) -> Result<(), Failure> {
    if warnings.is_empty() {
        return Ok(());
    }
    STDERR
        .print(&render(warnings, |_| (path.to_owned(), text)))
        .map_err(|error| Failure::io(Path::new("<stderr>"), error))
}

/// A missing primary path means the standalone input or manifest. A missing
/// related path means the first declaration belongs to the primary file.
fn render<'a>(
    diagnostics: &[Diagnostic],
    source: impl Fn(Option<&str>) -> (PathBuf, &'a str),
) -> Buffer {
    let mut reports = STDERR.buffer();
    let mut files = SimpleFiles::new();
    // Many missing inputs can point to one manifest. Index each buffer once.
    let mut ids = BTreeMap::new();
    for diagnostic in diagnostics {
        let mut file_id = |path| {
            *ids.entry(path).or_insert_with(|| {
                let (name, text) = source(path);
                files.add(single_line(name.display()), display_source(text))
            })
        };
        let primary = file_id(diagnostic.path.as_deref());
        let mut report = match diagnostic.severity {
            Severity::Error => Report::error(),
            Severity::Warning => Report::warning(),
        }
        .with_code(diagnostic.code)
        .with_message(diagnostic.message)
        .with_label(Label::primary(primary, display_range(&diagnostic.primary)))
        .with_note(format!("help: {}", diagnostic.help));
        if let Some(related) = &diagnostic.related {
            let previous = related
                .path
                .as_deref()
                .map_or(primary, |path| file_id(Some(path)));
            report = report.with_label(
                Label::secondary(previous, display_range(&related.span))
                    .with_message("first declared here"),
            );
        }
        emit(&mut reports, &files, &report);
    }
    reports
}

/// Paths can contain control characters that would split or restyle a report.
fn single_line(value: impl Display) -> String {
    value.to_string().replace(char::is_control, "?")
}

/// A span ending just after a line terminator would also show the next
/// line. Underline the visible part and keep empty spans at their start.
fn display_range(span: &Span) -> Range<usize> {
    let start = span.range().start;
    start..start + span.text().trim_end_matches(['\r', '\n']).len()
}

/// Keep byte offsets valid while making lone CRs visible to the LF-based
/// line index and preventing source control characters from reaching stderr.
fn display_source(text: &str) -> Cow<'_, str> {
    let mut display = Cow::Borrowed(text);
    for (index, ch) in text.char_indices() {
        let replacement = match ch {
            '\r' if !text[index..].starts_with("\r\n") => "\n",
            '\n' | '\r' | '\t' => continue,
            '\u{80}'..='\u{9f}' => "·",
            c if c.is_ascii_control() => "?",
            _ => continue,
        };
        display
            .to_mut()
            .replace_range(index..index + ch.len_utf8(), replacement);
    }
    display
}

/// All labels reference checked ranges in these immutable in-memory files.
fn emit(output: &mut Buffer, files: &SimpleFiles<String, Cow<'_, str>>, report: &Report<usize>) {
    emit_to_write_style(output, &Config::default(), files, report)
        .expect("valid source labels and an in-memory writer");
}
