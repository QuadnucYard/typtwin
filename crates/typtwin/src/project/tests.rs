//! Project scope, configured signatures and all-or-nothing batch validation.

use std::{cell::Cell, collections::BTreeMap};

use crate::{Language, Project};

/// Two independent files in one scope-free project.
const CONFIG: &str = r#"
version = 1
typst_root = "typst"
latex_root = "latex"
definitions = []
fragments = ["parts/one", "parts/two"]
"#;

#[test]
fn conversion_borrows_each_selected_input_once() {
    /// Count source accesses to catch an extra project pass without timing a test.
    #[derive(Default)]
    struct Buffer {
        /// Number of times the converter borrowed the source text.
        reads: Cell<usize>,
    }

    impl AsRef<str> for Buffer {
        fn as_ref(&self) -> &str {
            self.reads.set(self.reads.get() + 1);
            "Text"
        }
    }

    let project = Project::parse(CONFIG).unwrap();
    for from in [Language::Typst, Language::Latex] {
        let inputs = project
            .paths(from)
            .map(|path| (path, Buffer::default()))
            .collect::<BTreeMap<_, _>>();
        project.translate(from, &inputs).unwrap();
        for buffer in inputs.values() {
            assert_eq!(buffer.reads.get(), 1);
        }
    }
}

#[test]
fn no_batch_for_a_broken_final_input() {
    let project = Project::parse(CONFIG).unwrap();
    let inputs = BTreeMap::from([
        ("parts/one.tex", r"\section{Edited}"),
        ("parts/two.tex", r"$\frac{x}$"),
    ]);
    let errors = project.translate(Language::Latex, &inputs).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path.as_deref(), Some("parts/two.tex"));
    assert_eq!(errors[0].primary.range(), 9..10);
}

#[test]
fn missing_and_invalid_files_are_reported_together() {
    let project = Project::parse(CONFIG).unwrap();
    let inputs = BTreeMap::from([("parts/two.typ", "$frac(x)$")]);
    let errors = project.translate(Language::Typst, &inputs).unwrap_err();
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].primary.text(), "\"parts/one\"");
    assert_eq!(errors[1].path.as_deref(), Some("parts/two.typ"));
}
