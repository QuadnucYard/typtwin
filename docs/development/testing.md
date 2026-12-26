# Testing

Run the library cases first. Exercise new command behavior manually and
record the results before adding CLI harness coverage. Run
`cargo test --locked -p typtwin-cli --test cli` to check the executable
in temporary directories. Compare translated bytes directly and use
inline snapshots for the terminal reports.

## Built-in lookup

Run `cargo bench --locked -p typtwin --bench builtins` to time 1,000
image calls against growing sets of local declarations. The benchmark
parses both inputs and resolves the declarations before timing the calls.
Compare the median for direct Typst names with the median for qualified
LaTeX commands. A full scan makes both times grow with the scope.

## Library fixtures

Run `cargo test --locked -p typtwin-tests` for library fixtures and
runner checks. The `files` target discovers every `.typ` and `.tex`
under `tests/suite/files` before filtering. Each comment header
`--- id ---` begins a case with a unique name in that file.

Write the source literally. Add a `LaTeX:` or `Typst:` comment with
the authored counterpart. For multiple lines, put each on a separate
comment line after a vertical bar. Keep physical line endings. Use
`no-eol` to remove the final terminator. Each direction starts from
its own original and checks the return trip and a stable third pass.
Use `oneway` for a single translation and `exact` for reversible pairs.

Put an `Error:` or `Warning:` directive above its source line.
Give the code and optionally an `@` followed by a quoted, unique
substring of the line. A rejection has no translation assertion.

For a normalization, follow the target with the expected return in
the source language. For a deliberate omission, add `drop` and the
expected warning, then specify the return or use `oneway`. Every
subsequent pass uses strict input handling.

## Declaration indexing

Run `cargo bench --locked -p typtwin-resolve --bench declarations`.
Each sample resolves unique Typst declarations in a fresh scope.
The reported median excludes input construction, parsing and teardown.
Compare successive doublings on the same machine. A full scan of the
earlier declarations makes doubling the input cost roughly four times
as much.

## Browser checks

In `web` run `pnpm run check` and `pnpm run build`. Install the
Playwright Chromium headless shell and run `pnpm run test:e2e`.
Build and preview with the same `PAGES_BASE` to check a nested site.
The worker suite delays initialization, tests both edit directions
offline and retries a failed download.

Check the authored text after an omission. A fresh lossy result
allows copying but stays read-only. Pending and outdated results
remain unavailable for copying. A normalization warning alone
allows editing the verified translation.

The documentation suite checks page discovery against the public
Markdown files. It follows local links, verifies heading fragments
and exercises search in the built site. Keep internal records
outside the navigation and search index.

## Project fixtures

Run `cargo test --locked -p typtwin-tests --test projects`. The paired
trees under `tests/suite/projects` supply independent expected bytes.
The atlas checks a local forward reference, two cross-file references,
a citation and an unselected cover. Check the owner path and the exact
key bytes on both sides. A separate test edits the shared depth and
requires both documents to keep their symbolic uses.

The CLI project cases use disposable copies of the same paired trees.
Run `cargo test --locked -p typtwin-cli --test cli -- projects`.
Preview tests compare filesystem contents before and after the command.
Export checks compare the complete destination with selected counterparts
and make sure unselected main files stay out of the result.

The plates fixture links a figure and a table through their captions.
One external body is absent per tree and the other lies outside the
supported syntax. The checks cover a shared helper, a derived formula
and the exact owner of each caption reference.
