//! Time a fixed number of built-in lookups as the visible scope grows.

use std::{fmt::Write, hint::black_box, time::Instant};

use typtwin_model::{Language, Markup};
use typtwin_resolve::{Module, Scope};

/// Use the same section identity when emitting and decoding qualified names.
const SECTION: Module<'static> = Module::Local("one");

/// Resolve the same declarations under their Typst and LaTeX spellings.
fn scopes(count: usize) -> (Scope, Scope) {
    let mut source = String::new();
    for i in 0..count {
        writeln!(source, "#let value{i} = [A]").unwrap();
    }
    let mut typ = typtwin_typst::read(&source).unwrap();
    let mut direct = Scope::default();
    direct
        .resolve(&mut typ.body, Language::Typst, SECTION, Default::default())
        .unwrap();

    let emitted = typtwin_latex::write(&typ, Default::default());
    let mut tex = typtwin_latex::read(&emitted.text).unwrap();
    let mut encoded = Scope::default();
    encoded
        .resolve(&mut tex.body, Language::Latex, SECTION, Default::default())
        .unwrap();
    (direct, encoded)
}

/// Image calls only check visibility, so every trial can reuse the same scope.
fn median(mut scope: Scope, language: Language, calls: &mut Markup) -> u128 {
    let mut samples = [0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        scope
            .resolve(black_box(calls), language, SECTION, Default::default())
            .unwrap();
        *sample = start.elapsed().as_micros();
    }
    samples.sort_unstable();
    samples[samples.len() / 2]
}

/// Parse once and keep declarations outside the timed interval. An unshadowed
/// built-in used to require traversing every visible name at each call.
fn main() {
    let mut typ = typtwin_typst::read(&"#image(\"a.png\")\n".repeat(1000)).unwrap();
    let mut tex = typtwin_latex::read(&"\\includegraphics{a.png}\n".repeat(1000)).unwrap();
    for count in [500, 1000, 2000, 4000] {
        let (direct, encoded) = scopes(count);
        let typst = median(direct, Language::Typst, &mut typ.body);
        let latex = median(encoded, Language::Latex, &mut tex.body);
        println!("{count} names, 1000 image calls: Typst {typst} µs, LaTeX {latex} µs");
    }
}
