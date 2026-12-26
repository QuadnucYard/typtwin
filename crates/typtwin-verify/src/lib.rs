//! Independent checks over analyzed inputs. No writer is used here.

use typtwin_model::{Diagnostic, Fragment, Kind, Markup, Math, Span, Value};

/// Require tokens and gaps to partition exactly one snapshot.
/// Contiguity plus snapshot identity proves that the slices reproduce it.
pub fn coverage(fragment: &Fragment) -> Result<(), Diagnostic> {
    let source = &fragment.source;
    let mut end = 0;
    for token in &fragment.leaves {
        if !source.same_source(token) || token.range().start != end || token.text().is_empty() {
            return Err(incomplete(&source.at(end)));
        }
        end = token.range().end;
    }
    if end != source.text().len() {
        return Err(incomplete(&source.at(end)));
    }
    Ok(())
}

/// Locate the first byte where a reader lost the source partition.
fn incomplete(at: &Span) -> Diagnostic {
    at.error(
        "E_COVERAGE",
        "incomplete source coverage",
        "report the affected construct",
    )
}

/// Require the original import to be reconstructible byte for byte.
/// A header alone would disappear into an empty LaTeX file.
pub fn imports(input: &Fragment, expected: Option<&str>) -> Result<(), Diagnostic> {
    let actual = input.header.as_ref().map(Span::text);
    if actual != expected || (actual.is_some() && input.body.0.is_empty()) {
        let at = input.header.clone().unwrap_or_else(|| input.source.at(0));
        return Err(at.error(
            "E_IMPORT",
            "missing or non-reversible import",
            "use the exact leading wildcard import and the body's line ending",
        ));
    }
    Ok(())
}

/// Compare the reparsed target by meaning and sibling order. A stable but
/// incorrectly widened heading must fail even if all text is still present.
pub fn compare(input: &Fragment, target: &Fragment) -> Result<(), Diagnostic> {
    markup(&input.body, &target.body, &input.source)
}

/// Compare the children of one owner without crossing a markup boundary.
fn markup(input: &Markup, target: &Markup, owner: &Span) -> Result<(), Diagnostic> {
    // Removing a construct can join text runs. Match their exact bytes
    // without widening either source span across the omitted construct.
    let mut source = input
        .0
        .iter()
        .filter(|i| !matches!(i.kind, Kind::Omitted))
        .peekable();
    for b in &target.0 {
        let a = source.next().ok_or_else(|| changed(owner))?;
        match (&a.kind, &b.kind) {
            (Kind::Float(left), Kind::Float(right))
                if left.target == right.target
                    && left.label.text() == right.label.text()
                    && left.newline == right.newline =>
            {
                markup(&left.caption, &right.caption, &a.span)?
            }
            (Kind::Template(a), Kind::Template(b)) if a == b => {}
            (Kind::TextCall(a, x), Kind::TextCall(b, y)) if a == b && x.text() == y.text() => {}
            (
                Kind::Equation { display, body },
                Kind::Equation {
                    display: other,
                    body: target,
                },
            ) if display == other => math(body, target, &a.span)?,
            (Kind::Image { path: x, width: a }, Kind::Image { path: y, width: b })
                if x.text() == y.text() && a == b => {}
            (
                Kind::Define {
                    name: x,
                    value: Value::Integer(left),
                },
                Kind::Define {
                    name: y,
                    value: Value::Integer(right),
                },
            ) if x.resolved() == y.resolved() && left.text() == right.text() => {}
            (
                Kind::Define {
                    name: x,
                    value: Value::Applied(left),
                },
                Kind::Define {
                    name: y,
                    value: Value::Applied(right),
                },
            )
            | (
                Kind::Define {
                    name: x,
                    value: Value::Formula(left),
                },
                Kind::Define {
                    name: y,
                    value: Value::Formula(right),
                },
            ) if x.resolved() == y.resolved() => math(left, right, &a.span)?,
            (Kind::Use(a), Kind::Use(b)) if a.resolved() == b.resolved() => {}
            (
                Kind::Define {
                    name: x,
                    value: Value::Content(left),
                },
                Kind::Define {
                    name: y,
                    value: Value::Content(right),
                },
            ) if x.resolved() == y.resolved() => {
                markup(left, right, &a.span)?;
            }
            (Kind::Text, Kind::Text) => {
                let mut remaining = b
                    .span
                    .text()
                    .strip_prefix(a.span.text())
                    .ok_or_else(|| changed(&a.span))?;
                while let Some(next) = source.next_if(|i| matches!(i.kind, Kind::Text)) {
                    remaining = remaining
                        .strip_prefix(next.span.text())
                        .ok_or_else(|| changed(&next.span))?;
                }
                if !remaining.is_empty() {
                    return Err(changed(&a.span));
                }
            }
            (Kind::NonbreakingSpace, Kind::NonbreakingSpace) => {}
            (Kind::Percent, Kind::Percent) => {}
            (Kind::Linebreak, Kind::Linebreak) => {}
            (Kind::Block(left), Kind::Block(right))
                if left.iter().map(Span::text).eq(right.iter().map(Span::text)) => {}
            (Kind::Comment(left), Kind::Comment(right)) if left.text() == right.text() => {}
            (
                Kind::Heading {
                    level,
                    title,
                    label,
                },
                Kind::Heading {
                    level: other,
                    title: read,
                    label: key,
                },
            ) if level == other => {
                markup(title, read, &a.span)?;
                if label.as_ref().map(Span::text) != key.as_ref().map(Span::text) {
                    return Err(changed(label.as_ref().unwrap_or(&a.span)));
                }
            }
            (Kind::Styled(style, left), Kind::Styled(other, right)) if style == other => {
                markup(left, right, &a.span)?
            }
            (Kind::Code(left), Kind::Code(right)) if left == right => {}
            (Kind::List(k, left), Kind::List(j, right)) if k == j && left.len() == right.len() => {
                for (x, y) in left.iter().zip(right) {
                    if x.gap.as_ref().map(Span::text) != y.gap.as_ref().map(Span::text) {
                        return Err(changed(&a.span));
                    }
                    if x.term.as_ref().map(Span::text) != y.term.as_ref().map(Span::text) {
                        return Err(changed(&a.span));
                    }
                    markup(&x.body, &y.body, &a.span)?;
                }
            }
            (
                Kind::Reference {
                    key: left,
                    citation: x,
                },
                Kind::Reference {
                    key: right,
                    citation: y,
                },
            ) if x == y && left.text() == right.text() => {}
            _ => return Err(changed(&a.span)),
        }
    }
    if source.next().is_some() {
        return Err(changed(owner));
    }
    Ok(())
}

/// Compare each body only after confirming that both wrappers agree.
fn math(input: &Math, target: &Math, owner: &Span) -> Result<(), Diagnostic> {
    match (input, target) {
        (Math::Symbol { symbol: left, .. }, Math::Symbol { symbol: right, .. })
            if left == right => {}
        (
            Math::Quoted {
                text: left,
                operator: a,
                ..
            },
            Math::Quoted {
                text: right,
                operator: b,
                ..
            },
        ) if a == b && left.text() == right.text() => {}
        (Math::Bare(x), Math::Bare(y)) if x.resolved() == y.resolved() => {}
        (Math::Use { name: x, .. }, Math::Use { name: y, .. }) if x.resolved() == y.resolved() => {}
        (Math::Prime { base: left, .. }, Math::Prime { base: right, .. }) => {
            math(left, right, owner)?
        }
        (Math::Break(_), Math::Break(_)) => {}
        (
            Math::Grid {
                cases: a,
                parts: left,
                ..
            },
            Math::Grid {
                cases: b,
                parts: right,
                ..
            },
        ) if a == b => terms(left, right, owner)?,
        (Math::Literal(left), Math::Literal(right)) if left.text() == right.text() => {}
        (
            Math::Delimited {
                head,
                body,
                fence,
                padded,
                ..
            },
            Math::Delimited {
                head: other,
                body: read,
                fence: f,
                padded: p,
                ..
            },
        ) if f == fence && p == padded => {
            match (head, other) {
                (Some(a), Some(b)) => math(a, b, a.span())?,
                (None, None) => {}
                _ => return Err(changed(owner)),
            }
            math(body, read, body.span())?;
        }
        (
            Math::Scripts { base, scripts, .. },
            Math::Scripts {
                base: other,
                scripts: read,
                ..
            },
        ) => {
            math(base, other, base.span())?;
            if scripts.len() != read.len() {
                return Err(changed(owner));
            }
            for (left, right) in scripts.iter().zip(read) {
                if left.marker.text() != right.marker.text() {
                    return Err(changed(&left.marker));
                }
                math(&left.value, &right.value, left.value.span())?;
            }
        }
        (
            Math::Call {
                function,
                arguments,
                ..
            },
            Math::Call {
                function: other,
                arguments: read,
                ..
            },
        ) if function == other => terms(arguments, read, owner)?,
        (Math::Sequence { parts, .. }, Math::Sequence { parts: other, .. }) => {
            terms(parts, other, owner)?
        }
        (Math::Fraction(left), Math::Fraction(right)) => {
            math(&left.numerator, &right.numerator, left.numerator.span())?;
            math(
                &left.denominator,
                &right.denominator,
                left.denominator.span(),
            )?;
        }
        (
            Math::Unary {
                function: x,
                argument: left,
                ..
            },
            Math::Unary {
                function: y,
                argument: right,
                ..
            },
        ) if x == y => math(left, right, left.span())?,
        _ => return Err(changed(owner)),
    }
    Ok(())
}

/// Preserve sibling count and order, including the boundaries between arguments.
fn terms(left: &[Math], right: &[Math], owner: &Span) -> Result<(), Diagnostic> {
    if left.len() != right.len() {
        return Err(changed(owner));
    }
    for (a, b) in left.iter().zip(right) {
        math(a, b, a.span())?;
    }
    Ok(())
}

/// Report a mismatch at the original construct, including missing siblings.
fn changed(at: &Span) -> Diagnostic {
    at.error(
        "E_CHANGED",
        "translation changed the input",
        "report the affected construct",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_overlaps_and_foreign_offsets_are_rejected() {
        let source = Span::new("xy");
        let mut fragment = Fragment {
            header: None,
            source: source.clone(),
            leaves: vec![source.at(0), source.at(1)],
            body: Markup::default(),
        };
        coverage(&fragment).unwrap();
        fragment.leaves.pop();
        assert_eq!(coverage(&fragment).unwrap_err().primary.range(), 1..2);
        fragment.leaves.push(source.at(0));
        assert_eq!(coverage(&fragment).unwrap_err().code, "E_COVERAGE");
        fragment.leaves[1] = Span::new("xy").at(1);
        assert!(coverage(&fragment).is_err());
    }
}
