//! Parse section framing while leaving the bytes of both documents intact.

use std::path::Path;

use typtwin::{Language, Severity};

use super::{Annotation, Buffer, Case};

/// One physical line. The ending belongs to the data following a directive.
#[derive(Clone, Copy)]
struct Line<'a> {
    /// One-based line number in the fixture.
    number: usize,
    /// Content without its physical terminator.
    body: &'a str,
    /// Exact terminator, empty on an unterminated final line.
    ending: &'a str,
    /// Only column-zero directives with the right comment prefix qualify.
    directive: Option<&'a str>,
}

/// Split LF, CRLF and lone CR without inventing a final empty line.
fn lines<'a>(mut text: &'a str, marker: &str) -> Vec<Line<'a>> {
    let mut result = Vec::new();
    while !text.is_empty() {
        let end = text.find(['\r', '\n']).unwrap_or(text.len());
        let (body, rest) = text.split_at(end);
        let len = if rest.starts_with("\r\n") {
            2
        } else {
            usize::from(!rest.is_empty())
        };
        let (ending, tail) = rest.split_at(len);
        result.push(Line {
            number: result.len() + 1,
            body,
            ending,
            directive: body.strip_prefix(marker),
        });
        text = tail;
    }
    result
}

impl Buffer {
    /// Keep the original line even when the expectation prefix is stripped.
    fn push(&mut self, line: Line<'_>, content: &str) {
        self.lines.push((self.text.len(), line.number));
        self.text.push_str(content);
        self.text.push_str(line.ending);
    }

    /// Remove at most one final physical terminator.
    fn remove_ending(&mut self) {
        if self.text.ends_with("\r\n") {
            self.text.truncate(self.text.len() - 2);
        } else if self.text.ends_with(['\r', '\n']) {
            self.text.pop();
        }
    }
}

/// Read all sections in source order, reporting malformed framing at its origin.
pub(super) fn file(path: &Path, text: &str) -> Result<Vec<Case>, String> {
    let (from, marker) = if path.extension().is_some_and(|ext| ext == "typ") {
        (Language::Typst, "// ")
    } else {
        (Language::Latex, "% ")
    };
    let lines = lines(text, marker);
    let mut remaining = lines.as_slice();
    let mut cases = Vec::new();
    while let Some((header, rest)) = remaining.split_first() {
        if header.body.trim().is_empty() {
            remaining = rest;
            continue;
        }
        let next = rest
            .iter()
            .position(|line| line.directive.is_some_and(|s| s.starts_with("---")))
            .unwrap_or(rest.len());
        let (section, tail) = rest.split_at(next);
        let case = parse_section(path, from, *header, section)
            .map_err(|(line, message)| format!("{}:{line}: {message}", path.display()))?;
        cases.push(case);
        remaining = tail;
    }
    if cases.is_empty() {
        return Err(format!("{}:1: missing case header", path.display()));
    }
    Ok(cases)
}

/// Syntax failures carry physical line numbers until the file attaches its path.
type Parsed<T> = Result<T, (usize, &'static str)>;

/// One header and its input and expectation, excluding the next header.
fn parse_section(
    path: &Path,
    from: Language,
    header: Line<'_>,
    lines: &[Line<'_>],
) -> Parsed<Case> {
    let line = header.number;
    let fields = header
        .directive
        .and_then(|s| s.strip_prefix("--- "))
        .and_then(|s| s.strip_suffix(" ---"))
        .ok_or((line, "malformed case header"))?;
    let mut fields = fields.split_whitespace();
    let name = fields
        .next()
        .filter(|s| !s.contains("::"))
        .ok_or((line, "invalid case name"))?;
    let mut oneway = false;
    let mut no_eol = false;
    let mut exact = false;
    let mut drop = false;
    for flag in fields {
        let attribute = match flag {
            "oneway" => &mut oneway,
            "no-eol" => &mut no_eol,
            "exact" => &mut exact,
            "drop" => &mut drop,
            _ => return Err((line, "unknown case attribute")),
        };
        if *attribute {
            return Err((line, "repeated case attribute"));
        }
        *attribute = true;
    }
    if oneway && exact {
        return Err((line, "exact requires a reversible pair"));
    }

    let mut remaining = lines;
    let (mut input, annotations) = document(&mut remaining)?;
    let rejects = annotations
        .iter()
        .any(|note| note.severity == Severity::Error);
    let mut target = if rejects {
        if let Some(label) = remaining.first() {
            return Err((label.number, "an error case cannot assert output"));
        }
        if exact {
            return Err((line, "exact requires a reversible pair"));
        }
        None
    } else {
        Some(assertion(&mut remaining, from.other(), line)?)
    };
    let mut returned = None;
    if let Some(next) = remaining.first()
        && next
            .directive
            .is_some_and(|s| s.starts_with(language_label(from)))
    {
        if oneway || exact {
            return Err((next.number, "this case cannot assert a return spelling"));
        }
        returned = Some(assertion(&mut remaining, from, line)?);
    }
    if let Some(extra) = remaining.iter().find(|l| !l.body.trim().is_empty()) {
        return Err((extra.number, "unexpected content after assertion"));
    }
    if drop
        && (exact || target.is_none() || annotations.is_empty() || (!oneway && returned.is_none()))
    {
        return Err((
            line,
            "drop requires warnings and either a return spelling or oneway",
        ));
    }
    if no_eol {
        input.remove_ending();
        for buffer in target.iter_mut().chain(&mut returned) {
            buffer.remove_ending();
        }
    }
    Ok(Case {
        path: path.to_owned(),
        line,
        id: name.to_owned(),
        from,
        input,
        target,
        returned,
        drop,
        annotations,
        oneway,
    })
}

/// Extract source until the first language assertion. Stack consecutive
/// annotations without including their bytes in the document or its offsets.
fn document(remaining: &mut &[Line<'_>]) -> Parsed<(Buffer, Vec<Annotation>)> {
    let mut input = Buffer::default();
    let mut annotations = Vec::new();
    let mut pending = Vec::new();
    while let Some((current, rest)) = remaining.split_first() {
        if let Some(directive) = current.directive {
            if directive.starts_with("Typst:") || directive.starts_with("LaTeX:") {
                break;
            }
            if let Some(text) = directive.strip_prefix("Error:") {
                pending.push((current.number, Severity::Error, text));
                *remaining = rest;
                continue;
            }
            if let Some(text) = directive.strip_prefix("Warning:") {
                pending.push((current.number, Severity::Warning, text));
                *remaining = rest;
                continue;
            }
        }
        for (line, severity, text) in pending.drain(..) {
            let note = Annotation::parse(
                severity,
                text,
                current.number,
                current.body,
                input.text.len(),
            )
            .map_err(|message| (line, message))?;
            if annotations.contains(&note) {
                return Err((line, "repeated diagnostic annotation"));
            }
            annotations.push(note);
        }
        input.push(*current, current.body);
        *remaining = rest;
    }
    if let Some((line, ..)) = pending.first() {
        return Err((*line, "diagnostic has no following source line"));
    }
    Ok((input, annotations))
}

/// Consume exactly one inline or block assertion, leaving subsequent lines
/// for section validation.
fn assertion(remaining: &mut &[Line<'_>], language: Language, header: usize) -> Parsed<Buffer> {
    let (label, rest) = remaining
        .split_first()
        .ok_or((header, "missing target assertion"))?;
    let prefix = language_label(language);
    let content = label
        .directive
        .and_then(|d| d.strip_prefix(prefix))
        .ok_or((label.number, "unexpected language assertion"))?;
    *remaining = rest;
    let mut target = Buffer::default();
    if content.is_empty() {
        while let Some((row, rest)) = remaining.split_first()
            && let Some(value) = row.directive.and_then(|s| s.strip_prefix('|'))
        {
            target.push(*row, value.strip_prefix(' ').unwrap_or(value));
            *remaining = rest;
        }
        if target.lines.is_empty() {
            return Err((label.number, "empty expectation block"));
        }
    } else {
        let value = content
            .strip_prefix(' ')
            .ok_or((label.number, "missing space after label"))?;
        target.push(*label, value);
    }
    Ok(target)
}

/// Select the assertion prefix independently of the file's comment style.
fn language_label(language: Language) -> &'static str {
    match language {
        Language::Typst => "Typst:",
        Language::Latex => "LaTeX:",
    }
}
