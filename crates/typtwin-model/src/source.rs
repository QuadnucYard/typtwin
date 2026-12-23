//! Checked UTF-8 locations in immutable source snapshots.

use std::{fmt, ops::Range, sync::Arc};

/// A checked half-open UTF-8 byte range in one immutable source snapshot.
#[derive(Clone)]
pub struct Span {
    /// Sharing the allocation keeps locations valid after a reader returns.
    source: Arc<str>,
    /// Both endpoints are character boundaries in the original buffer.
    range: Range<usize>,
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Diagnostics must not accidentally dump the entire input.
        self.range.fmt(f)
    }
}

impl Span {
    /// Start a distinct snapshot, even if an earlier buffer has identical bytes.
    pub fn new(text: &str) -> Self {
        Self {
            source: text.into(),
            range: 0..text.len(),
        }
    }

    /// Restrict this span to absolute offsets, rejecting split characters.
    pub fn slice(&self, range: Range<usize>) -> Option<Self> {
        if range.start < self.range.start || range.end > self.range.end {
            return None;
        }
        self.source.get(range.clone())?;
        Some(Self {
            source: self.source.clone(),
            range,
        })
    }

    /// Locate a character at a known token boundary, or an empty span at EOF.
    pub fn at(&self, offset: usize) -> Self {
        let len = self.source[offset..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
        self.slice(offset..offset + len)
            .expect("token boundary in source")
    }

    /// Source preceding this span, for line and column rendering even when
    /// the related declaration comes from a different input buffer.
    pub fn prefix(&self) -> &str {
        &self.source[..self.range.start]
    }

    /// True when only horizontal indentation precedes this token on its line.
    pub fn starts_line(&self) -> bool {
        self.prefix()
            .rsplit(['\r', '\n'])
            .next()
            .expect("line prefix")
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t'))
    }

    /// True when the remaining physical line contains only whitespace.
    pub fn ends_line(&self) -> bool {
        self.source[self.range.end..]
            .split(['\r', '\n'])
            .next()
            .expect("line suffix")
            .trim()
            .is_empty()
    }

    /// Return absolute byte offsets in the input.
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// Borrow the exact bytes selected by this span as UTF-8.
    pub fn text(&self) -> &str {
        &self.source[self.range.clone()]
    }

    /// Check snapshot identity before combining offsets from different spans.
    pub fn same_source(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.source, &other.source)
    }

    /// Cover adjacent syntax in this snapshot, including any delimiters
    /// between the two ends.
    pub fn through(&self, last: &Span) -> Self {
        assert!(self.same_source(last) && self.range.start <= last.range.start);
        Self {
            source: self.source.clone(),
            range: self.range.start..last.range.end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_are_absolute_and_snapshot_specific() {
        let source = Span::new("λx");
        assert_eq!(source.at(0).range(), 0..2);
        assert_eq!(source.at(2).text(), "x");
        assert_eq!(source.at(3).range(), 3..3);
        assert!(source.slice(1..3).is_none());
        assert!(source.slice(0..4).is_none());
        assert!(source.same_source(&source.at(2)));
        assert!(!source.same_source(&Span::new("λx")));
    }
}
