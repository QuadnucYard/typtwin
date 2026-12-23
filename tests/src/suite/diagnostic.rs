//! Match public diagnostics to the annotated source, never the directive itself.

use std::ops::Range;

use typtwin::{Diagnostic, Severity};

use super::{Buffer, Case};

/// An unanchored expectation checks the source line. An anchor also requires
/// both byte endpoints in the extracted document.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Annotation {
    /// Distinguish an expected rejection from a nonblocking warning.
    pub severity: Severity,
    /// Public diagnostic identifier.
    code: String,
    /// Physical source line following the annotation stack.
    pub line: usize,
    /// Absolute byte range of the optional literal within the document.
    range: Option<Range<usize>>,
}

impl Annotation {
    /// Resolve a quoted literal only on the affected line. Comparing the
    /// first and last occurrence also detects overlapping matches.
    pub fn parse(
        severity: Severity,
        directive: &str,
        line: usize,
        body: &str,
        offset: usize,
    ) -> Result<Self, &'static str> {
        let (code, range) = match directive.trim().split_once(" @ ") {
            Some((code, anchor)) => {
                let literal = anchor
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .filter(|s| !s.is_empty())
                    .ok_or("expected a nonempty quoted anchor")?;
                let start = body.find(literal).ok_or("missing diagnostic anchor")?;
                if body.rfind(literal) != Some(start) {
                    return Err("ambiguous diagnostic anchor");
                }
                let start = offset + start;
                (code, Some(start..start + literal.len()))
            }
            None => (directive.trim(), None),
        };
        if code.is_empty()
            || !code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err("invalid diagnostic code");
        }
        Ok(Self {
            severity,
            code: code.to_owned(),
            line,
            range,
        })
    }

    /// The actual span always comes from the library, including for EOF.
    fn matches(&self, origin: &Buffer, diagnostic: &Diagnostic) -> bool {
        let actual = diagnostic.primary.range();
        self.severity == diagnostic.severity
            && self.code == diagnostic.code
            && self.line == origin.line(actual.start, 0)
            && self.range.as_ref().is_none_or(|range| *range == actual)
    }
}

impl Case {
    /// Consume each diagnostic once. Match narrower anchors first so a
    /// line-only assertion cannot steal a more specific match.
    pub(super) fn diagnostics(
        &self,
        origin: &Buffer,
        expected: &[Annotation],
        actual: &[Diagnostic],
    ) -> Result<(), String> {
        let mut remaining: Vec<_> = actual.iter().collect();
        for item in expected
            .iter()
            .filter(|e| e.range.is_some())
            .chain(expected.iter().filter(|e| e.range.is_none()))
        {
            let Some(index) = remaining.iter().position(|d| item.matches(origin, d)) else {
                return Err(format!(
                    "{}:{}: expected {item:?}, observed {actual:?}",
                    self.path.display(),
                    item.line
                ));
            };
            remaining.swap_remove(index);
        }
        if let Some(extra) = remaining.first() {
            let line = origin.line(extra.primary.range().start, self.line);
            return Err(format!(
                "{}:{line}: unexpected diagnostic {extra:?}, expected {expected:?}",
                self.path.display()
            ));
        }
        Ok(())
    }
}
