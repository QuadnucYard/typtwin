//! A single leading wildcard header with a recoverable physical terminator.

use typtwin_model::{Diagnostic, Span};

use crate::syntax::{Node, Syntax, statement_start};

/// Locate precisely the import and its newline. Manifest policy determines
/// the expected path and verification checks the complete original spelling.
pub(super) fn read(source: &Span, tree: &Node<'_>) -> Result<Option<Span>, Diagnostic> {
    let mut nodes = tree.children();
    if nodes.next().is_none_or(|n| n.kind() != Syntax::Hash) {
        return Ok(None);
    }
    let Some(import) = nodes.next().filter(|n| n.kind() == Syntax::ModuleImport) else {
        return Ok(None);
    };
    let end = import.range().end;
    let Some(eol) = terminator(&source.text()[end..]) else {
        return Err(invalid(source, &source.at(0), &import));
    };
    Ok(source.slice(0..end + eol.len()))
}

/// Reject later, repeated and unterminated directives at their actual location.
pub(super) fn invalid(source: &Span, hash: &Span, import: &Node<'_>) -> Diagnostic {
    statement_start(source, hash, import).error(
        "E_IMPORT",
        "unsupported import header",
        "use one leading wildcard import on its own line",
    )
}

/// Derive the configured prefix from the body that survives translation.
/// A body without a terminator always implies LF.
pub fn prefix(path: &str, body: &str) -> String {
    let eol = body
        .find(['\r', '\n'])
        .and_then(|start| terminator(&body[start..]))
        .unwrap_or("\n");
    format!("#import \"{path}\": *{eol}")
}

/// Preserve a CRLF pair as one terminator even before additional blank lines.
fn terminator(text: &str) -> Option<&'static str> {
    ["\r\n", "\n", "\r"]
        .into_iter()
        .find(|end| text.starts_with(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_uses_only_the_first_body_ending() {
        assert_eq!(
            prefix("defs.typ", "A\r\nB\n"),
            "#import \"defs.typ\": *\r\n"
        );
        assert_eq!(prefix("defs.typ", "A"), "#import \"defs.typ\": *\n");
    }

    #[test]
    fn misplaced_or_unterminated_headers_point_to_the_keyword() {
        for text in ["#import \"other.typ\": *", "π\n#import \"other.typ\": *\n"] {
            let error = crate::read(text).unwrap_err();
            assert_eq!(error.code, "E_IMPORT");
            assert_eq!(error.primary.text(), "#import");
        }
    }
}
