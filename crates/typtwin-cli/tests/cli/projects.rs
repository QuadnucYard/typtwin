//! Verify project commands against disposable copies of independently authored trees.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use tempfile::{TempDir, tempdir};

use super::convert;

/// Record relative paths and exact contents, including unselected files.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let name = PathBuf::from(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            for (path, bytes) in files(&entry.path()) {
                result.insert(name.join(path), bytes);
            }
        } else {
            result.insert(name, fs::read(entry.path()).unwrap());
        }
    }
    result
}

/// Keep authored inputs immutable even when checking edits and alias rejection.
fn fixture(name: &str) -> TempDir {
    let dir = tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/suite/projects")
        .join(name);
    for (path, bytes) in files(&root) {
        let target = dir.path().join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
    dir
}

/// Capture the complete project before and after a read-only invocation.
fn preview(root: &Path, from: &str, status: i32) -> String {
    let before = files(root);
    let output = convert(
        root,
        &["--from", from, "--config", "typtwin.toml"],
        b"ignored pipe",
        status,
    );
    assert_eq!(files(root), before);
    if status == 0 {
        assert!(output.stderr.is_empty());
        String::from_utf8(output.stdout).unwrap()
    } else {
        String::from_utf8(output.stderr).unwrap().replace('\\', "/")
    }
}

/// Compare fresh exports to the exact projection and verify untouched originals.
fn exports(name: &str, selected: &[&str]) {
    for (from, to, ext) in [("typst", "latex", "tex"), ("latex", "typst", "typ")] {
        let dir = fixture(name);
        let root = dir.path();
        let before = files(root);
        let expected = selected
            .iter()
            .map(|stem| {
                let path = PathBuf::from(format!("{stem}.{ext}"));
                (path.clone(), before[&Path::new(to).join(path)].clone())
            })
            .collect::<BTreeMap<_, _>>();
        assert!(preview(root, from, 0).is_empty());
        if from == "latex" {
            fs::create_dir(root.join("out")).unwrap();
        }
        let output = convert(
            root,
            &["--config", "typtwin.toml", "--from", from, "--out", "out"],
            b"",
            0,
        );
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
        assert_eq!(files(&root.join("out")), expected);
        let mut actual = files(root);
        actual.retain(|path, _| !path.starts_with("out"));
        assert_eq!(actual, before);
    }
}

#[test]
fn export_only_the_selected_atlas_files() {
    exports("atlas", &["shared", "parts/map", "parts/key"]);
}

#[test]
fn one_shared_edit_changes_one_diff_hunk() {
    let dir = fixture("atlas");
    let root = dir.path();
    fs::write(root.join("typst/shared.typ"), "#let depth = $06$\n").unwrap();
    let diff = preview(root, "typst", 0);
    assert_eq!(diff.matches("+++ ").count(), 1);
    assert!(diff.contains("+++ b/latex/shared.tex"));
    assert!(diff.contains(r"+\newcommand{\depth}{\ensuremath{06}}"));
    fs::remove_file(root.join("latex/parts/key.tex")).unwrap();
    assert!(preview(root, "typst", 0).contains("--- /dev/null\n+++ b/latex/parts/key.tex"));
    assert!(!root.join("latex/parts/key.tex").exists());
}

#[test]
fn no_pipe_selects_the_default_manifest_and_a_pipe_stays_standalone() {
    let dir = fixture("atlas");
    let root = dir.path();
    let before = files(root);
    let output = Command::new(env!("CARGO_BIN_EXE_typtwin"))
        .current_dir(root)
        .args(["convert", "--from", "typst"])
        .output()
        .unwrap();
    assert!(output.status.success() && output.stdout.is_empty());
    assert_eq!(
        convert(root, &["--from", "typst"], b"Pipe", 0).stdout,
        b"Pipe"
    );
    assert_eq!(files(root), before);
}

/// A project export can inherit a pipe. Explicit stdin still selects a fragment.
#[test]
fn select_the_default_project_for_out_even_with_piped_input() {
    for (from, to, ext) in [("typst", "latex", "tex"), ("latex", "typst", "typ")] {
        let dir = fixture("atlas");
        let root = dir.path();
        let expected = files(&root.join(to));
        let result = convert(root, &["--from", from, "--out", "copy"], b"ignored", 0);
        assert!(result.stdout.is_empty() && result.stderr.is_empty());
        let actual = files(&root.join("copy"));
        assert_eq!(actual.len(), 3);
        for stem in ["shared", "parts/map", "parts/key"] {
            let path = PathBuf::from(format!("{stem}.{ext}"));
            assert_eq!(actual[&path], expected[&path]);
        }
        assert_eq!(files(&root.join(to)), expected);
    }
}

#[test]
fn keep_piped_fragment_outputs_independent_of_project_discovery() {
    let dir = fixture("atlas");
    let root = dir.path();
    for args in [
        &["--from", "typst", "-o", "short.tex"][..],
        &["--from", "typst", "-", "--out", "explicit.tex"],
    ] {
        let result = convert(root, args, b"Fragment", 0);
        assert!(result.stdout.is_empty() && result.stderr.is_empty());
        assert_eq!(
            fs::read(root.join(args.last().unwrap())).unwrap(),
            b"Fragment"
        );
    }
    let stdout = convert(root, &["--from", "typst", "--out", "-"], b"Pipe", 0);
    assert_eq!(stdout.stdout, b"Pipe");
    let plain = tempdir().unwrap();
    convert(
        plain.path(),
        &["--from", "typst", "--out", "single.tex"],
        b"Text",
        0,
    );
    assert_eq!(fs::read(plain.path().join("single.tex")).unwrap(), b"Text");
}

#[test]
fn validate_the_last_input_before_creating_any_output() {
    let dir = fixture("atlas");
    let root = dir.path();
    let path = root.join("typst/parts/key.typ");
    let mut input = fs::read_to_string(&path).unwrap();
    input.push_str("#let depth = $4$\n");
    fs::write(path, input).unwrap();
    let message = preview(root, "typst", 2);
    assert!(message.contains("typst/parts/key.typ") && message.contains("typst/shared.typ"));
    convert(
        root,
        &[
            "--from",
            "typst",
            "--config",
            "typtwin.toml",
            "-o",
            "new/out",
        ],
        b"",
        2,
    );
    assert!(!root.join("new").exists());
}

#[test]
fn occupied_and_protected_destinations_remain_unmodified() {
    let dir = fixture("atlas");
    let root = dir.path();
    fs::create_dir(root.join("occupied")).unwrap();
    fs::write(root.join("occupied/notes"), "keep").unwrap();
    let before = files(root);
    for path in ["occupied", "latex/child", "typst/child", ".typtwin/cache"] {
        convert(
            root,
            &["--from", "latex", "--config", "typtwin.toml", "--out", path],
            b"",
            2,
        );
        assert_eq!(files(root), before);
        if path != "occupied" {
            assert!(!root.join(path).exists());
        }
    }
}

#[test]
fn reject_a_hard_link_between_the_two_trees() {
    let dir = fixture("atlas");
    let root = dir.path();
    let target = root.join("latex/parts/key.tex");
    fs::remove_file(&target).unwrap();
    fs::hard_link(root.join("typst/parts/key.typ"), target).unwrap();
    assert!(preview(root, "typst", 2).contains("physical file alias"));
}

#[cfg(unix)]
#[test]
fn refuse_linked_counterparts_and_export_parents() {
    use std::os::unix::fs::symlink;
    let dir = fixture("atlas");
    let root = dir.path();
    let target = root.join("latex/parts/key.tex");
    fs::remove_file(&target).unwrap();
    symlink("missing", &target).unwrap();
    convert(
        root,
        &["--config", "typtwin.toml", "--from", "typst"],
        b"",
        2,
    );
    symlink("typst", root.join("alias")).unwrap();
    convert(
        root,
        &[
            "--config",
            "typtwin.toml",
            "--from",
            "typst",
            "--out",
            "alias/copy",
        ],
        b"",
        2,
    );
    assert!(!root.join("typst/copy").exists());
}

/// Registrations describe external bodies without adding them to either export.
#[test]
fn export_captions_and_shared_helpers_without_external_bodies() {
    exports("plates", &["symbols", "parts/chart", "parts/data"]);
}

#[test]
fn a_mismatched_float_or_helper_blocks_the_batch() {
    let dir = fixture("plates");
    let root = dir.path();
    let path = root.join("typst/parts/data.typ");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, text.replace("levels.typ", "ghost.typ")).unwrap();
    let failure = preview(root, "typst", 2);
    assert!(failure.contains("E_TARGET") && failure.contains("typst/parts/data.typ"));
    convert(
        root,
        &[
            "--config",
            "typtwin.toml",
            "--from",
            "typst",
            "--out",
            "out",
        ],
        b"",
        2,
    );
    assert!(!root.join("out").exists());

    let path = root.join("latex/symbols.tex");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, text.replace("TagWord", "Missing")).unwrap();
    let failure = preview(root, "latex", 2);
    assert!(failure.contains("latex/symbols.tex") && failure.contains("Missing"));
}

/// A new empty counterpart has no line diff, so its headers carry the change.
#[test]
fn distinguish_an_absent_counterpart_from_an_empty_file() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("typtwin.toml"),
        r#"version = 1
typst_root = "typst"
latex_root = "latex"
definitions = []
fragments = ["empty"]
"#,
    )
    .unwrap();
    fs::create_dir(root.join("typst")).unwrap();
    fs::write(root.join("typst/empty.typ"), b"").unwrap();
    assert_eq!(
        preview(root, "typst", 0),
        "--- /dev/null\n+++ b/latex/empty.tex\n"
    );
    fs::create_dir(root.join("latex")).unwrap();
    fs::write(root.join("latex/empty.tex"), b"").unwrap();
    assert!(preview(root, "typst", 0).is_empty());
}

/// Select roots beside the alternate manifest, but export relative to the caller.
#[test]
fn preview_and_export_locate_the_same_normalization() {
    let dir = fixture("atlas");
    let root = dir.path();
    let path = root.join("typst/parts/key.typ");
    let mut input = fs::read_to_string(&path).unwrap();
    input.push_str("\n$x/y$\n");
    let line = input.lines().count();
    fs::write(path, input).unwrap();

    let cwd = tempdir().unwrap();
    fs::write(cwd.path().join("typtwin.toml"), "invalid [configuration").unwrap();
    let config = root.join("typtwin.toml");
    let mut args = vec!["--from", "typst", "--config", config.to_str().unwrap()];
    let before = files(root);
    let diff = convert(cwd.path(), &args, b"", 0);
    assert!(
        String::from_utf8(diff.stdout)
            .unwrap()
            .contains(r"+$\frac{x}{y}$")
    );
    args.extend(["--out", "new"]);
    let export = convert(cwd.path(), &args, b"", 0);
    assert!(export.stdout.is_empty());
    assert_eq!(diff.stderr, export.stderr);
    let report = String::from_utf8(diff.stderr).unwrap().replace('\\', "/");
    assert!(report.contains("W_CANONICAL"));
    assert!(report.contains(&format!("typst/parts/key.typ:{line}:2")));
    assert!(
        fs::read_to_string(cwd.path().join("new/parts/key.tex"))
            .unwrap()
            .ends_with("$\\frac{x}{y}$\n")
    );
    assert_eq!(files(root), before);
}

/// A late encoding error blocks earlier diffs and any destination creation.
#[test]
fn reject_invalid_bytes_in_the_last_selected_file() {
    let dir = fixture("atlas");
    let root = dir.path();
    fs::remove_file(root.join("latex/shared.tex")).unwrap();
    fs::write(root.join("typst/parts/key.typ"), b"\xff").unwrap();
    let report = preview(root, "typst", 2);
    assert!(report.contains("E_UTF8") && report.contains("typst/parts/key.typ:1:1"));
    let output = convert(
        root,
        &[
            "--from",
            "typst",
            "--config",
            "typtwin.toml",
            "--out",
            "new",
        ],
        b"",
        2,
    );
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().replace('\\', "/"),
        report
    );
    assert!(!root.join("new").exists());
}
