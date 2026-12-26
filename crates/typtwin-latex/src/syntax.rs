//! Adapt MiTeX tokens and balanced groups to checked source ranges.

pub(crate) use mitex_parser::syntax::{SyntaxElement as Element, SyntaxKind as Syntax};
use mitex_parser::{CommandSpec, parse_without_macro};
use typtwin_model::{Diagnostic, Name, Span};

/// Return the root siblings and leaf partition only after checking every
/// token against the buffer parsed by MiTeX. All spans use original bytes.
pub(crate) fn parse(source: &Span) -> Result<(Vec<Element>, Vec<Span>), Diagnostic> {
    let text = source.text();
    // MiTeX omits environment delimiters from byte ranges. Substitute
    // equal-width control words only for supported environments.
    let mut lexed = text.to_owned();
    for env in [
        "itemize",
        "enumerate",
        "description",
        "aligned",
        "cases",
        "figure",
        "figure*",
        "table",
        "table*",
    ] {
        lexed = lexed
            .replace(&format!(r"\begin{{{env}}}"), &format!(r"\Begin{{{env}}}"))
            .replace(&format!(r"\end{{{env}}}"), &format!(r"\End{{{env}}}"));
    }
    let tree = parse_without_macro(&lexed, CommandSpec::new(Default::default()));
    let mut leaves = Vec::new();
    let mut end = 0;
    for token in tree
        .descendants_with_tokens()
        .filter_map(Element::into_token)
    {
        let range = token.text_range();
        let range = usize::from(range.start())..usize::from(range.end());
        // Some constructs, such as environments, can omit delimiters from
        // the syntax tree. Stop at the first mismatch before using its offsets.
        if range.start != end || lexed.get(range.clone()) != Some(token.text()) {
            return Err(source.at(end).error(
                "E_COVERAGE",
                "LaTeX tokens differ from source",
                "use supported document markup",
            ));
        }
        end = range.end;
        leaves.push(source.slice(range).expect("checked token"));
    }
    if end != text.len() {
        return Err(source.at(end).unsupported());
    }
    let children: Vec<_> = tree.children_with_tokens().collect();
    Ok((children, leaves))
}

/// Locate a node after its underlying token bytes have been checked.
pub(crate) fn locate(source: &Span, node: &Element) -> Span {
    let range = node.text_range();
    source
        .slice(usize::from(range.start())..usize::from(range.end()))
        .expect("checked syntax range")
}

/// MiTeX can wrap a whole base before an apostrophe or superscript.
/// Expose the siblings at this level, keeping command groups intact
/// so even a terminator followed by a possessive stays with its name.
pub(crate) fn tokens(nodes: &[Element]) -> Vec<Element> {
    let mut pending: Vec<_> = nodes.iter().rev().cloned().collect();
    let mut result = Vec::new();
    while let Some(node) = pending.pop() {
        match node.kind() {
            Syntax::ItemText | Syntax::ItemAttachComponent | Syntax::ClauseArgument => {
                let start = pending.len();
                pending.extend(
                    node.as_node()
                        .expect("token container")
                        .children_with_tokens(),
                );
                pending[start..].reverse();
            }
            _ => result.push(node),
        }
    }
    result
}

/// Retain only the control word for lookup. Never accept an escaped symbol.
pub(crate) fn command(source: &Span, node: &Element) -> Result<Name, Diagnostic> {
    let span = locate(source, node);
    let Some(word) = span.text().strip_prefix('\\') else {
        return Err(span.unsupported());
    };
    if node.kind() != Syntax::ItemCmd
        || word.is_empty()
        || !word.bytes().all(|c| c.is_ascii_alphabetic())
    {
        return Err(span.unsupported());
    }
    Ok(Name::new(
        source
            .slice(span.range().start + 1..span.range().end)
            .expect("control word"),
    ))
}

/// Consume a nonempty, balanced curly group. MiTeX can recover a missing
/// closing brace as an unterminated node, so check both concrete ends.
pub(crate) fn argument(
    source: &Span,
    nodes: &mut &[Element],
    offset: usize,
) -> Result<(Span, Vec<Element>), Diagnostic> {
    let missing = |at| {
        source.at(at).error(
            "E_ARITY",
            "expected a nonempty braced argument",
            "supply a complete group",
        )
    };
    let Some((node, rest)) = nodes.split_first() else {
        return Err(missing(offset));
    };
    if node.kind() != Syntax::ItemCurly {
        return Err(missing(offset));
    }
    let group = locate(source, node);
    let mut items = node.as_node().expect("curly group").children_with_tokens();
    if items.next().is_none_or(|n| n.kind() != Syntax::TokenLBrace) {
        return Err(missing(offset));
    }
    let mut children: Vec<_> = items.collect();
    if children
        .pop()
        .is_none_or(|n| n.kind() != Syntax::TokenRBrace)
    {
        return Err(missing(group.range().end));
    }
    if children.is_empty() {
        return Err(missing(group.range().end - 1));
    }
    *nodes = rest;
    Ok((group, children))
}
