//! Read and write Typst without evaluation.

mod imports;
mod markup;
mod math;
mod normalization;
mod syntax;

pub use imports::prefix;
pub use markup::write;
pub use normalization::normalizations;
use syntax::{Node, collect_leaves};
use typst_syntax::parse;
use typtwin_model::{Diagnostic, Fragment, Rules, Span, TranslationOptions, UnsupportedPolicy};

/// Read a standalone buffer, rejecting unsupported input.
pub fn read(text: &str) -> Result<Fragment, Diagnostic> {
    read_with_policy(text, UnsupportedPolicy::Error)
}

/// Collect original leaves even for syntax omitted by explicit request.
pub fn read_with_policy(text: &str, policy: UnsupportedPolicy) -> Result<Fragment, Diagnostic> {
    read_selected(
        text,
        Rules {
            options: TranslationOptions {
                unsupported: policy,
                ..TranslationOptions::default()
            },
            ..Rules::default()
        },
        false,
    )
}

/// Only a selected fragment sharing definitions may have a header.
/// Preserve the header separately for exact validation against the manifest.
pub fn read_selected(text: &str, rules: Rules<'_>, shared: bool) -> Result<Fragment, Diagnostic> {
    let source = Span::new(text);
    let root = parse(text);
    let tree = Node::new(&root);
    let header = if shared {
        imports::read(&source, &tree)?
    } else {
        None
    };
    let start = header.as_ref().map_or(0, |span| span.range().end);
    let body = markup::read(&source, rules, &tree, true, start)?;
    let mut leaves = Vec::new();
    collect_leaves(&source, &tree, &mut leaves);
    Ok(Fragment {
        header,
        source,
        leaves,
        body,
    })
}
