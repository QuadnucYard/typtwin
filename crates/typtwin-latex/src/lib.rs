//! Read and write LaTeX without macro expansion.

mod markup;
mod math;
mod syntax;

pub use markup::write;
use typtwin_model::{Diagnostic, Fragment, Rules, Span};

/// Read a standalone buffer, rejecting unsupported input.
pub fn read(text: &str) -> Result<Fragment, Diagnostic> {
    read_with_rules(text, Rules::default())
}

/// Collect original leaves even for syntax omitted by explicit request.
pub fn read_with_rules(text: &str, rules: Rules<'_>) -> Result<Fragment, Diagnostic> {
    let source = Span::new(text);
    let (children, leaves) = syntax::parse(&source)?;
    let body = markup::read(&source, &children, true, rules)?;
    Ok(Fragment {
        header: None,
        source,
        leaves,
        body,
    })
}
