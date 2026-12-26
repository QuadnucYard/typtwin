//! Check independently authored project trees and the identity of each use.

use std::{collections::BTreeMap, fs, path::PathBuf};

use typtwin::{Language, Project, Target};

/// Load only selected paths. Neither the caller nor the converter needs a main file.
fn inputs(name: &str, from: Language) -> (Project, BTreeMap<String, String>) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("suite/projects")
        .join(name);
    let project = Project::parse(&fs::read_to_string(root.join("typtwin.toml")).unwrap()).unwrap();
    let dir = root.join(project.root(from));
    let buffers = project
        .paths(from)
        .map(|p| (p.to_owned(), fs::read_to_string(dir.join(p)).unwrap()))
        .collect();
    (project, buffers)
}

/// Compare the complete selected projection with its authored counterpart.
fn paired(name: &str) {
    for from in [Language::Typst, Language::Latex] {
        let (project, source) = inputs(name, from);
        let (_, expected) = inputs(name, from.other());
        let batch = project.translate(from, &source).unwrap();
        assert_eq!(batch.files().len(), expected.len());
        for (path, file) in batch.files() {
            assert_eq!(file.text(), expected[path], "{name}/{path}");
            assert!(file.warnings().is_empty(), "{name}/{path}");
        }
    }
}

/// Prove forward, local, cross-file, citation and external resolution separately.
#[test]
fn atlas_resolves_the_selected_label_owners() {
    paired("atlas");
    for from in [Language::Typst, Language::Latex] {
        let (project, source) = inputs("atlas", from);
        let batch = project.translate(from, &source).unwrap();
        let paths: Vec<_> = project.paths(from).collect();
        let expected = [
            (1, "reef", Some(1)),
            (1, "legend", Some(2)),
            (1, "chart", None),
            (2, "map", Some(1)),
            (2, "cover", None),
        ];
        assert_eq!(batch.references().len(), expected.len());
        for (site, (file, key, owner)) in batch.references().iter().zip(expected) {
            assert_eq!(site.path, paths[file]);
            assert_eq!(site.key, key);
            assert_eq!(&source[&site.path][site.range.clone()], key);
            match (&site.target, owner) {
                (Target::Label { path, range }, Some(i)) => {
                    assert_eq!(path, paths[i]);
                    assert_eq!(&source[path][range.clone()], key);
                }
                (Target::Citation, None) if key == "chart" => {}
                (Target::External, None) if key == "cover" => {}
                _ => panic!("incorrect target for {site:?}"),
            }
        }
    }
}

/// Editing one digit changes one declaration and leaves both uses untouched.
#[test]
fn shared_depth_edit_is_local_in_both_directions() {
    for from in [Language::Typst, Language::Latex] {
        let (project, mut source) = inputs("atlas", from);
        let (_, mut expected) = inputs("atlas", from.other());
        for (direction, tree) in [(from, &mut source), (from.other(), &mut expected)] {
            let shared = tree
                .get_mut(project.paths(direction).next().unwrap())
                .unwrap();
            assert_eq!(shared.matches("05").count(), 1);
            *shared = shared.replace("05", "06");
        }
        for (path, file) in project.translate(from, &source).unwrap().files() {
            assert_eq!(file.text(), expected[path]);
        }
    }
}

/// The include paths are opaque. The labels belong to the editable wrappers.
#[test]
fn captions_can_reference_another_selected_float() {
    paired("plates");
    for from in [Language::Typst, Language::Latex] {
        let (project, source) = inputs("plates", from);
        let paths: Vec<_> = project.paths(from).collect();
        let batch = project.translate(from, &source).unwrap();
        let expected = [(1, "coast", 1), (1, "levels", 2), (2, "coast", 1)];
        assert_eq!(batch.references().len(), expected.len());
        for (site, (file, key, owner)) in batch.references().iter().zip(expected) {
            assert_eq!(&source[paths[file]][site.range.clone()], key);
            let Target::Label { path, range } = &site.target else {
                panic!("unresolved {key}")
            };
            assert_eq!(site.path, paths[file]);
            assert_eq!(path, paths[owner]);
            assert_eq!(&source[path][range.clone()], key);
        }
    }
}
