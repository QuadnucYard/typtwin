//! Literal forms shared by both adapters.

use crate::{Diagnostic, Span};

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
