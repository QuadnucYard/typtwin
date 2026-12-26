//! Exercise the compiled command with isolated files and real standard streams.

mod projects;

use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
    process::{Command, Output, Stdio},
};

use insta::assert_snapshot;
use tempfile::tempdir;

/// Authored inputs include multibyte text and trailing spaces with no final LF.
const TYPST: &str = "= Résumé\r\n\r\n*Body*  ";
/// Keep the counterpart independent of the forward translation.
const LATEX: &str = "\\section{Résumé}\r\n\r\n\\textbf{Body}  ";
/// Dynamic loops require evaluation, outside the fragment converter's scope.
const LOOP: &str = "#for i in (1, 2) [Hello]";

/// Feed small inputs through a pipe and close it before waiting for EOF.
/// Capture both streams so failures can also assert the absence of output.
fn convert(dir: &Path, args: &[&str], input: &[u8], status: i32) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_typtwin"))
        .current_dir(dir)
        .arg("convert")
        .args(args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A named file can finish before the parent gets to the unused pipe.
    if let Err(error) = child.stdin.take().unwrap().write_all(input) {
        assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    if status != 0 {
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(!output.stderr.is_empty(), "{output:?}");
    }
    output
}

/// File selection is independent of stdin and any neighboring configuration.
#[test]
fn files_select_the_language_and_preserve_bytes() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("typtwin.toml"), "invalid [configuration").unwrap();
    for (name, source, expected) in [("note.typ", TYPST, LATEX), ("note.tex", LATEX, TYPST)] {
        fs::write(root.join(name), source).unwrap();
        let output = convert(root, &[name], b"\xff", 0);
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.is_empty());
        assert_eq!(fs::read(root.join(name)).unwrap(), source.as_bytes());
    }
}

/// Unfamiliar paths need a direction. A conflict takes precedence over open errors.
#[test]
fn validate_the_direction_before_opening_files() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("fragment"), LATEX).unwrap();
    convert(root, &["fragment"], b"", 2);
    let output = convert(root, &["fragment", "--from", "latex"], b"", 0);
    assert_eq!(output.stdout, TYPST.as_bytes());
    let error = convert(root, &["missing.tex", "--from", "typst"], b"", 2);
    assert_snapshot!(String::from_utf8(error.stderr).unwrap(), @"error: --from contradicts the file extension");
    convert(root, &["missing.tex"], b"", 3);
}

/// Both spellings of stdin require a language, including for empty input.
#[test]
fn standard_streams_accept_explicit_or_implicit_paths() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let implicit = convert(root, &[], b"", 2);
    let explicit = convert(root, &["-"], b"", 2);
    assert_eq!(implicit.stderr, explicit.stderr);
    assert_snapshot!(String::from_utf8(implicit.stderr).unwrap(), @"error: stdin requires --from");
    let forward = convert(root, &["--from", "typst"], TYPST.as_bytes(), 0);
    assert_eq!(forward.stdout, LATEX.as_bytes());
    let back = convert(
        root,
        &["-", "--from", "latex", "--out", "-"],
        LATEX.as_bytes(),
        0,
    );
    assert_eq!(back.stdout, TYPST.as_bytes());
    let empty = convert(root, &["--from", "latex"], b"", 0);
    assert!(empty.stdout.is_empty() && empty.stderr.is_empty());
}

/// A multibyte prefix gives the byte offset and displayed column different values.
#[test]
fn invalid_utf8_reports_the_end_of_the_valid_prefix() {
    let dir = tempdir().unwrap();
    let output = convert(dir.path(), &["--from", "typst"], b"\xc3\xa9\nok\xff", 2);
    assert_snapshot!(String::from_utf8(output.stderr).unwrap(), @r"
    error[E_UTF8]: invalid UTF-8 at byte 5
      ┌─ <stdin>:2:3
      │
    2 │ ok
      │   ^
      │
      = help: supply UTF-8 text
    ");
}

/// Dropping a bounded construct still reports the missing source to stderr.
#[test]
fn a_loop_needs_explicit_permission_to_drop_content() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("loop.typ"), LOOP).unwrap();
    let strict = convert(root, &["loop.typ", "-o", "blocked.tex"], b"", 2);
    assert!(!root.join("blocked.tex").exists());
    assert_snapshot!(String::from_utf8(strict.stderr).unwrap(), @r"
    error[E_UNSUPPORTED]: unsupported syntax
      ┌─ loop.typ:1:1
      │
    1 │ #for i in (1, 2) [Hello]
      │ ^^^^
      │
      = help: use supported document markup
    ");
    let input = format!("ok\n{LOOP}\n");
    let dropped = convert(
        root,
        &["--from", "typst", "--unsupported", "drop"],
        input.as_bytes(),
        0,
    );
    assert_eq!(dropped.stdout, b"ok\n\n");
    assert_snapshot!(String::from_utf8(dropped.stderr).unwrap(), @r"
    warning[W_DROPPED]: unsupported content omitted
      ┌─ <stdin>:2:1
      │
    2 │ #for i in (1, 2) [Hello]
      │ ^^^^^^^^^^^^^^^^^^^^^^^^
      │
      = help: keep the original source to recover the omitted content
    ");
}

/// A bad delimiter or duplicate label blocks the entire write even in drop mode.
#[test]
fn malformed_or_ambiguous_sources_leave_no_file() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let args = ["--from", "typst", "--unsupported", "drop", "-o", "out.tex"];
    for source in ["*broken", "= A <one>\n\n= B <one>"] {
        convert(root, &args, source.as_bytes(), 2);
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    }
}

/// A selected output receives the entire translation without a second copy on stdout.
#[test]
fn create_fresh_files_from_paths_and_pipes() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("note.typ"), TYPST).unwrap();
    fs::create_dir(root.join("result")).unwrap();
    let file = convert(root, &["note.typ", "-o", "result/new.tex"], b"", 0);
    assert!(file.stdout.is_empty() && file.stderr.is_empty());
    assert_eq!(
        fs::read(root.join("result/new.tex")).unwrap(),
        LATEX.as_bytes()
    );
    let pipe = convert(
        root,
        &["--from", "latex", "--output", "new.typ"],
        LATEX.as_bytes(),
        0,
    );
    assert!(pipe.stdout.is_empty() && pipe.stderr.is_empty());
    assert_eq!(fs::read(root.join("new.typ")).unwrap(), TYPST.as_bytes());
}

/// Refuse occupied paths and missing parents without leaving temporary files.
#[test]
fn a_failed_write_preserves_the_source_and_destination() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("note.typ"), TYPST).unwrap();
    fs::write(root.join("old.tex"), "previous").unwrap();
    for name in ["note.typ", "old.tex", "missing/new.tex"] {
        convert(root, &["note.typ", "-o", name], b"", 3);
        assert_eq!(fs::read(root.join("note.typ")).unwrap(), TYPST.as_bytes());
        assert_eq!(fs::read(root.join("old.tex")).unwrap(), b"previous");
        assert_eq!(fs::read_dir(root).unwrap().count(), 2);
    }
}

/// A dangling link is an occupied entry even though its target is absent.
#[cfg(unix)]
#[test]
fn a_destination_symlink_cannot_redirect_output() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("note.typ"), TYPST).unwrap();
    for target in ["note.typ", "absent"] {
        symlink(target, root.join("link")).unwrap();
        convert(root, &["note.typ", "-o", "link"], b"", 3);
        assert_eq!(fs::read_link(root.join("link")).unwrap(), Path::new(target));
        assert_eq!(fs::read(root.join("note.typ")).unwrap(), TYPST.as_bytes());
        assert!(!root.join("absent").exists());
        fs::remove_file(root.join("link")).unwrap();
    }
}

/// The source language, destination and spelling options remain independent.
#[test]
fn template_commands_round_trip_with_both_fraction_styles() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("input.typ"), "$abs(x) / 2$").unwrap();
    let default = convert(root, &["input.typ"], b"", 0);
    assert_eq!(default.stdout, br"$\frac{\left|x\right|}{2}$");
    let result = convert(
        root,
        &["input.typ", "--latex-compat", "-o", "out.tex"],
        b"",
        0,
    );
    assert!(result.stdout.is_empty() && result.stderr.is_empty());
    let tex = fs::read(root.join("out.tex")).unwrap();
    assert_eq!(tex, br"$\frac{\abs{x}}{2}$");
    convert(root, &["out.tex"], b"", 2);
    let frac = convert(
        root,
        &[
            "--from",
            "latex",
            "--latex-compat",
            "--typst-fraction-style",
            "frac",
        ],
        &tex,
        0,
    );
    assert_eq!(frac.stdout, b"$frac(abs(x), 2)$");
    let slash = convert(
        root,
        &["out.tex", "--latex-compat", "--fraction-style", "slash"],
        b"",
        0,
    );
    assert_eq!(slash.stdout, b"$abs(x) / 2$");
    let invalid = convert(
        root,
        &["--from", "latex", "--latex-compat"],
        br"$\abs{}$",
        2,
    );
    assert!(
        String::from_utf8(invalid.stderr)
            .unwrap()
            .contains("E_ARITY")
    );
}

/// A duplicate name needs both the attempted binding and the original site.
#[test]
fn collision_reports_both_declarations() {
    let dir = tempdir().unwrap();
    let out = convert(
        dir.path(),
        &["--from", "typst"],
        b"#let leftName = [A]\n#let leftName = [B]\n",
        2,
    );
    assert_snapshot!(String::from_utf8(out.stderr).unwrap(), @r"
    error[E_NAME_COLLISION]: name already bound in this scope
      ┌─ <stdin>:2:6
      │
    1 │ #let leftName = [A]
      │      -------- first declared here
    2 │ #let leftName = [B]
      │      ^^^^^^^^
      │
      = help: choose a distinct name
    ");
}
