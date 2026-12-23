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
