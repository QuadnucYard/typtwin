//! Map generated text back to the source spans that produced it.

use crate::{Diagnostic, Severity, Span};

/// Unverified bytes and their origins. Only a new parse can establish meaning.
#[derive(Debug, Default)]
pub struct Emission {
    /// Bytes to pass to the target reader.
    pub text: String,
    /// Every intentional loss, in emission order.
    pub warnings: Vec<Diagnostic>,
    /// Consecutive output end offsets paired with the source that produced them.
    origins: Vec<(usize, Span)>,
}

impl Emission {
    /// Associate generated syntax with its enclosing source construct.
    pub fn push(&mut self, text: &str, origin: &Span) {
        if !text.is_empty() {
            self.text.push_str(text);
            self.origins.push((self.text.len(), origin.clone()));
        }
    }

    /// Emit an operand or gap verbatim.
    pub fn copy(&mut self, origin: &Span) {
        self.push(origin.text(), origin);
    }

    /// Account for a complete omitted span without emitting placeholder bytes.
    pub fn omit(&mut self, source: &Span) {
        self.warnings.push(Diagnostic {
            code: "W_DROPPED",
            severity: Severity::Warning,
            primary: source.clone(),
            path: None,
            related: None,
            message: "unsupported content omitted",
            help: "keep the original source to recover the omitted content",
        });
    }

    /// Insert a reconstructed prefix once the emitted body determines
    /// its line ending. Shift only generated offsets, never input spans.
    pub fn prepend(&mut self, prefix: &str, owner: &Span) {
        self.text.insert_str(0, prefix);
        for (end, _) in &mut self.origins {
            *end += prefix.len();
        }
        self.origins.insert(0, (prefix.len(), owner.clone()));
    }

    /// Recover the original extent when the target reader joins consecutive
    /// copies into one token. Reject partial writes, gaps and rewritten bytes
    /// so a generated delimiter cannot widen an authored diagnostic.
    pub fn joined_origin(&self, target: &Span) -> Option<Span> {
        let range = target.range();
        let first = self.origins.partition_point(|(end, _)| *end <= range.start);
        let start = first.checked_sub(1).map_or(0, |i| self.origins[i].0);
        let (first_end, origin) = self.origins.get(first)?;
        if start != range.start || *first_end >= range.end {
            return None;
        }
        let mut offset = start;
        let mut expected = origin.range().start;
        for (end, span) in &self.origins[first..] {
            if *end > range.end
                || !origin.same_source(span)
                || span.range().start != expected
                || self.text.get(offset..*end)? != span.text()
            {
                return None;
            }
            if *end == range.end {
                return Some(origin.through(span));
            }
            offset = *end;
            expected = span.range().end;
        }
        None
    }

    /// Map a readback failure to the author, using the last origin for EOF.
    pub fn origin(&self, offset: usize) -> Option<&Span> {
        self.origins
            .iter()
            .find(|(end, _)| offset < *end)
            .or_else(|| self.origins.last())
            .map(|(_, span)| span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A missing source byte or generated prefix makes a wider range unsafe.
    #[test]
    fn joined_tokens_require_complete_adjacent_copies() {
        let source = Span::new("xy z");
        let mut out = Emission::default();
        out.copy(&source.at(0));
        out.copy(&source.at(1));
        out.copy(&source.at(3));
        let target = Span::new(&out.text);
        assert_eq!(
            out.joined_origin(&target.slice(0..2).unwrap())
                .unwrap()
                .text(),
            "xy"
        );
        assert!(out.joined_origin(&target).is_none());
        let mut changed = Emission::default();
        changed.push("a", &source.at(0));
        changed.copy(&source.at(1));
        assert!(changed.joined_origin(&Span::new(&changed.text)).is_none());
    }

    #[test]
    fn generated_bytes_map_back_to_their_own_origins() {
        let source = Span::new("λx");
        let mut out = Emission::default();
        out.push("abc", &source.at(0));
        out.copy(&source.at(2));
        assert_eq!(out.origin(2).unwrap().range(), 0..2);
        assert_eq!(out.origin(3).unwrap().range(), 2..3);
        assert_eq!(out.origin(4).unwrap().range(), 2..3);
    }
}
