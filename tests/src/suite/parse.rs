//! Parse section framing while leaving the bytes of both documents intact.

use std::path::Path;

use typtwin::Language;

use super::{Buffer, Case};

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
    for flag in fields {
        let attribute = match flag {
            "oneway" => &mut oneway,
            "no-eol" => &mut no_eol,
            "exact" => &mut exact,
            _ => return Err((line, "unknown case attribute")),
        };
        if *attribute {
            return Err((line, "repeated case attribute"));
        }
        *attribute = true;
    }
    let mut input = Buffer::default();
    let mut remaining = lines.iter().copied().peekable();
    let (label, content) = loop {
        let current = remaining.next().ok_or((line, "missing target assertion"))?;
        if let Some(directive) = current.directive {
            let target = match from {
                Language::Typst => "LaTeX:",
                Language::Latex => "Typst:",
            };
            if let Some(value) = directive.strip_prefix(target) {
                break (current, value);
            }
            if directive.starts_with("Typst:") || directive.starts_with("LaTeX:") {
                return Err((current.number, "expected the opposite language"));
            }
        }
        input.push(current, current.body);
    };
    let mut target = Buffer::default();
    if content.is_empty() {
        while let Some(row) = remaining.next_if(|l| l.directive.is_some_and(|s| s.starts_with('|')))
        {
            let value = &row.directive.expect("block row")[1..];
            target.push(row, value.strip_prefix(' ').unwrap_or(value));
        }
        if target.lines.is_empty() {
            return Err((label.number, "empty expectation block"));
        }
    } else {
        let value = content
            .strip_prefix(' ')
            .ok_or((label.number, "missing space after label"))?;
        target.push(label, value);
    }
    if let Some(extra) = remaining.find(|l| !l.body.trim().is_empty()) {
        return Err((extra.number, "unexpected content after assertion"));
    }
    if no_eol {
        input.remove_ending();
        target.remove_ending();
    }
    Ok(Case {
        path: path.to_owned(),
        line,
        id: name.to_owned(),
        from,
        input,
        target,
        oneway,
    })
}
