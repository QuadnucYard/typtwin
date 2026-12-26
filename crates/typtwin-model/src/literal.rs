//! Literal forms that must remain inert across both languages.

use crate::{Diagnostic, Span};
impl Span {
    /// Validate the literal target of an image command without file access.
    pub fn image_path(&self) -> Result<Self, Diagnostic> {
        if !matches!(self.text().as_bytes(), [b'"', .., b'"'] | [b'{', .., b'}']) {
            return Err(self.unsupported());
        }
        let path = self
            .slice(self.range().start + 1..self.range().end.saturating_sub(1))
            .ok_or_else(|| self.unsupported())?;
        let Some((stem, "png" | "jpg" | "jpeg" | "pdf")) = path.text().rsplit_once('.') else {
            return Err(path.unsupported());
        };
        if stem.split('/').any(|p| {
            p.is_empty()
                || !p
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        }) {
            return Err(path.unsupported());
        }
        Ok(path)
    }

    /// Extract a literal key from `<...>` or `{...}`. Report malformed
    /// delimiters at the token and invalid keys at the enclosed text.
    pub fn label_key(&self) -> Result<Self, Diagnostic> {
        // Both ASCII delimiters must be present before trimming a byte
        // from each end of a caller-supplied UTF-8 span.
        if !matches!(self.text().as_bytes(), [b'<', .., b'>'] | [b'{', .., b'}']) {
            return Err(self.unsupported());
        }
        let key = self
            .slice(self.range().start + 1..self.range().end - 1)
            .ok_or_else(|| self.unsupported())?;
        key.check_key()?;
        Ok(key)
    }

    /// Validate a reference outside its original delimiters.
    pub fn check_key(&self) -> Result<(), Diagnostic> {
        let key = self;
        if key.text().is_empty()
            || key.text().starts_with([':', '.'])
            || !key
                .text()
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
        {
            return Err(key.unsupported());
        }
        Ok(())
    }
}

impl Span {
    /// Require a nonempty literal term that is inert inside a TeX item label.
    pub fn check_term(&self) -> Result<(), Diagnostic> {
        let text = self.text();
        if text.is_empty()
            || text.trim() != text
            || !text
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-'))
        {
            return Err(self.unsupported());
        }
        Ok(())
    }
}

/// Validate one line of literal code. TeX would collapse repeated spaces
/// and give active characters special meaning inside a command argument.
pub fn inline_code(text: &str) -> bool {
    !text.is_empty()
        && !text.contains("  ")
        && text
            .bytes()
            .all(|c| (b' '..=b'~').contains(&c) && !b"\\^~{}#$%&`".contains(&c))
}

impl Span {
    /// Extract one inert name from paired string or command delimiters.
    pub fn plain_argument(&self) -> Result<Self, Diagnostic> {
        let text = self
            .slice(self.range().start + 1..self.range().end.saturating_sub(1))
            .ok_or_else(|| self.unsupported())?;
        if text.text().is_empty()
            || !text
                .text()
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'+' | b','))
        {
            return Err(self.unsupported());
        }
        Ok(text)
    }
}

/// Check a nonempty run of ASCII digits without converting its value.
pub fn is_integer(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// Recognize one ASCII letter or an unsigned number in either
/// language. Keep the text in its span so leading zeros and long runs survive.
pub fn is_math_literal(text: &str) -> bool {
    matches!(text.as_bytes(), [b'a'..=b'z' | b'A'..=b'Z']) || is_integer(text) || decimal(text)
}

/// Single-byte punctuation that is inert in both math readers. Structural
/// delimiters and escaped characters belong to their respective adapters.
pub fn math_punctuation(byte: u8) -> bool {
    b"!*,+-.:;<=>?|".contains(&byte)
}

/// Recognize a complete measurement without interpreting the number.
/// Keep both digit runs exactly as written.
pub fn decimal(text: &str) -> bool {
    text.split_once('.')
        .is_some_and(|(whole, fraction)| is_integer(whole) && is_integer(fraction))
}

/// Track nested delimiters inside an already identified block comment.
/// Start with the opening delimiter and feed either the entire token or
/// successive physical lines. A line break always separates delimiters.
#[derive(Default)]
pub struct BlockDepth(usize);

impl BlockDepth {
    /// Return the byte just after the outer close in this chunk, or
    /// continue on the next line. Never consume a live suffix as payload.
    pub fn scan(&mut self, text: &str) -> Option<usize> {
        let mut bytes = text.as_bytes();
        while let [first, second, rest @ ..] = bytes {
            match (first, second) {
                (b'/', b'*') => self.0 += 1,
                (b'*', b'/') => {
                    self.0 = self.0.checked_sub(1)?;
                    if self.0 == 0 {
                        return Some(text.len() - rest.len());
                    }
                }
                _ => {
                    bytes = &bytes[1..];
                    continue;
                }
            }
            // Delimiters cannot overlap, even in a run such as /*/.
            bytes = rest;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::Span;

    #[test]
    fn malformed_label_delimiters_report_the_original_span() {
        for token in ["", "<", "λ", "<key}", "{key>", "key", "λkeyλ"] {
            let span = Span::new(token);
            let error = span.label_key().unwrap_err();
            assert_eq!(error.code, "E_UNSUPPORTED");
            assert!(error.primary.same_source(&span));
            assert_eq!(error.primary.range(), span.range());
        }
    }

    #[test]
    fn label_keys_keep_absolute_utf8_offsets_inside_both_delimiters() {
        for token in ["<λ>", "{λ}", "<>", "{}"] {
            let source = Span::new(&format!("π{token}"));
            let label = source.slice(2..source.range().end).unwrap();
            if token.len() == 2 {
                assert_eq!(label.label_key().unwrap_err().primary.range(), 3..3);
            } else {
                let key = label.label_key().unwrap();
                assert_eq!(key.range(), 3..5);
                assert_eq!(key.text(), "λ");
            }
        }
    }
}
