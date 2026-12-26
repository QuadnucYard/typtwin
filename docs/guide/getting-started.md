# Getting started

Start with one UTF-8 fragment. Keep the main document, layout and
build settings in the surrounding project. Check the supported
[markup](../reference/markup.md) before choosing your input.

## Run from a checkout

With stable Rust 1.98 or later, run `cargo run --locked -- convert --help`
in the repository root. To work from the directory containing your
documents, build once with `cargo build --locked -p typtwin-cli`.
The executable is `typtwin` under `target/debug/`.

## Check the first conversion

Pass the source path to [`typtwin convert`](../reference/cli.md).
A `.typ` file produces LaTeX and a `.tex` file produces Typst.
The verified fragment goes to standard output by default.
Read [diagnostics](../reference/diagnostics.md) on standard error.
Keep the original when a warning reports omitted content.

[Convert a file or stream](converting-files.md) to save a fresh copy
and check the [return trip](../reference/round-trip.md). Compare the
result before editing either version. Compile the full document
separately to check its appearance in your template.

## Try an edit in the browser

The [playground](playground.md) runs the converter locally. Use it
to check a short passage or [formula](../reference/math.md) before
converting a whole file. Either pane can supply the next edit.

## Move to a project

When several sections use the same declarations, follow
[Working with projects](working-with-projects.md). Preview your
selection in one direction, inspect the diff and export to a separate
directory. The main documents continue to own the inclusion order.
