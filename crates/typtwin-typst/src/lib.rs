//! Read and write Typst without evaluation.

mod markup;
mod math;
mod normalization;
mod syntax;

pub use markup::write;
pub use normalization::normalizations;
use syntax::{Node, collect_leaves};
use typst_syntax::parse;
use typtwin_model::{Diagnostic, Fragment, Span, UnsupportedPolicy};

/// Read a standalone buffer, rejecting unsupported input.
pub fn read(text: &str) -> Result<Fragment, Diagnostic> {
    read_with_policy(text, UnsupportedPolicy::Error)
}

/// Collect original leaves even for syntax omitted by explicit request.
pub fn read_with_policy(text: &str, policy: UnsupportedPolicy) -> Result<Fragment, Diagnostic> {
    let source = Span::new(text);
    let root = parse(text);
    let tree = Node::new(&root);
    let body = markup::read(&source, policy, &tree, true)?;
    let mut leaves = Vec::new();
    collect_leaves(&source, &tree, &mut leaves);
    Ok(Fragment {
        source,
        leaves,
        body,
    })
}
