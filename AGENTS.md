# Working on typtwin

typtwin aims to create a headless LaTeX twin of a Typst project while keeping
both trees editable. A one-character edit to a symbol definition should
change only its paired definition. Tracked synchronization is deferred.

The [frozen design](docs/internal/plans/design.md) and
[implementation guide](docs/internal/plans/implementation.md)
describe the intended boundaries. Introduce crates with their first
consumers. Update dependency rules alongside them. Keep workspace
dependencies before third-party dependencies in a separate group.
Keep local references outside tracked sources and release artifacts.

## Development workflow

1. Use Jujutsu. Start with `jj status`, `jj log` and `jj diff`. Check
   the parent and preserve unrelated work.
2. Build small vertical slices. Start with a concrete input and test
   both directions and malformed neighbors in the library. Exercise
   the library harness before wiring the feature into the CLI.
3. Test the CLI manually and record the results before adding CLI
   harness coverage. Keep examples in tests or internal records until
   their publication is explicitly approved.
4. Run the relevant checks and review `jj diff --git`. Finish with
   `jj commit`, inspect `jj show @-` and confirm `jj status`.

Use Conventional Commits with an imperative `type(scope): subject` line.
Omit the scope when it adds nothing. **Every commit needs a detailed body**
after a blank line. Explain the problem, the observable effect and any design
decision or trade-off that matters. Wrap prose at 72 columns. Properly use backticks.

```text
refactor: isolate command-line dependencies

Building the library used to compile the argument parser. Give the CLI
its own package so library users can build without terminal dependencies.
Keep the executable name and command output unchanged.
```

## Documentation

Keep [proposals](docs/internal/README.md) frozen. Add current guides,
reference and development pages with the behavior they describe.
Use synthetic examples and keep private material outside the repository.

## Preserve editable source

- Limit conversion to the selected input. In configured projects translate
  only the stems listed in the manifest. Leave main documents and templates
  alone. Never evaluate Typst, expand TeX macros or flatten includes.
- Resolve declarations and uses by identity and scope. Preserve parameter
  slots, argument boundaries and grouping even when two definitions look alike.
- Account for every input byte using half-open UTF-8 byte ranges. Preserve
  comments, indentation, blank-line runs, mixed line endings and final newline
  state. Report any permitted normalization with its source location.
- Only the CLI writes files. Validate the entire selected batch before writing.
  Report unsupported input at its source. Drop content only on explicit
  request and only at known boundaries. Ambiguity always blocks output.

## Protect both trees

- Keep previews read-only and fresh exports separate from tracked writes.
  If tracking is selected, compare each side with its own accepted snapshot.
  Never use timestamps to decide which side wins. Keep status read-only.
  A direction filter cannot override a conflict. Advance only accepted
  pairs after a successful batch.
- Keep local state, backups and any excluded content out of generated fragments
  and exports. Use generic examples and project-relative paths in documentation.
  Omit personal names, account identifiers and machine-specific details.

## Document the code

- Use Rust doc comments (`//!` and `///`) for public and private items.
  Explain each item's purpose, the assumptions it relies on and the
  guarantees it provides. Describe errors and side effects where relevant.
  Link to related items instead of repeating their contracts.
- Inside functions, place `//` comments beside non-obvious logic. Explain
  why a branch, ordering constraint or edge case matters and what could
  go wrong if it changed. Avoid restating obvious operations.
- Update item docs and inline comments in the same commit as the code
  they describe.

## Workspace checks

Use stable Rust for builds, tests, Clippy and rustdoc. Format with
`cargo +nightly fmt --all` for import grouping.
[CI](.github/workflows/ci.yml) treats warnings as errors and pins the
revision of `cargo-depform` and `cargo-stylecheck`.

```sh
cargo +nightly fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo test --locked --workspace
```

Use `cargo machete` for unused dependencies, `cargo depform check` for
workspace dependencies, `cargo stylecheck` for Rust and manifest layout,
and `typos` for spelling. To match CI, run nextest and doctests separately.

```sh
cargo nextest run --locked --workspace --all-features
cargo test --locked --workspace --all-features --doc
```


## Verify behavior

Where available, use local supplemental cases for exact pairs, declared
normalizations and diagnostic anchors. For fixes, reproduce the failure
before changing the implementation.

Run `cargo test --locked -p typtwin-tests` for the library fixtures and runner checks.
Run `cargo test --locked -p typtwin-cli --test cli` for command-line coverage.
