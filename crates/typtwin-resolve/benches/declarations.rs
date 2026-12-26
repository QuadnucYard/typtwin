//! Measure declaration indexing without timing parsing or source construction.

use std::{hint::black_box, time::Instant};

use typtwin_model::{Item, Kind, Language, Markup, Name, Span, Value};
use typtwin_resolve::{Module, Scope};

/// Give every insertion a fresh name so collision checks always miss.
fn declarations(count: usize) -> Markup {
    let mut text = String::new();
    let mut ranges = Vec::with_capacity(count);
    for i in 0..count {
        let start = text.len();
        text.push_str("#let ");
        let name = text.len();
        text.push_str(&format!("value{i:04}"));
        let end = text.len();
        text.push_str(" = $");
        let digit = text.len();
        text.push_str("1$");
        ranges.push((start..text.len(), name..end, digit));
        text.push('\n');
    }

    let source = Span::new(&text);
    Markup(
        ranges
            .into_iter()
            .map(|(item, name, digit)| Item {
                span: source.slice(item).unwrap(),
                kind: Kind::Define {
                    name: Name::new(source.slice(name).unwrap()),
                    value: Value::Integer(source.at(digit)),
                },
            })
            .collect(),
    )
}

/// Report the median at each doubling without a machine-specific time limit.
fn main() {
    for count in [500, 1000, 2000, 4000] {
        let mut samples = [0; 7];
        for sample in &mut samples {
            let mut body = declarations(count);
            let mut scope = Scope::default();
            let start = Instant::now();
            scope
                .resolve(
                    &mut body,
                    Language::Typst,
                    Module::Standalone,
                    Default::default(),
                )
                .unwrap();
            *sample = start.elapsed().as_micros();
            black_box((body, scope));
        }
        samples.sort_unstable();
        println!("{count} declarations: {} µs", samples[samples.len() / 2]);
    }
}
