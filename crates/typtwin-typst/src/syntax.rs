//! Map concrete Typst nodes and leaf offsets to the authored snapshot.

pub(crate) use typst_syntax::{LinkedNode as Node, SyntaxKind as Syntax};
use typtwin_model::Span;

/// Translate absolute parser offsets into a checked source location.
pub(crate) fn locate(source: &Span, node: &Node<'_>) -> Span {
    source
        .slice(node.range())
        .expect("concrete Typst node within source")
}

/// Include the adjacent keyword in a statement diagnostic. A recovered
/// expression may have no keyword, in which case only the hash is certain.
pub(crate) fn statement_start(source: &Span, hash: &Span, node: &Node<'_>) -> Span {
    match node.leftmost_leaf() {
        Some(word) if word.kind().is_keyword() && word.offset() == hash.range().end => {
            hash.through(&locate(source, &word))
        }
        _ => hash.clone(),
    }
}

/// Record each token once, descending only through validated markup.
pub(crate) fn collect_leaves(source: &Span, node: &Node<'_>, leaves: &mut Vec<Span>) {
    if node.children().len() == 0 {
        if !node.is_empty() {
            leaves.push(locate(source, node));
        }
    } else {
        for child in node.children() {
            collect_leaves(source, &child, leaves);
        }
    }
}
