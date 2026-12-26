# Contributing

Start with a small, synthetic input. For a bug, reproduce the failure
before editing the implementation. Write down the expected bytes in
each direction and a nearby case that should still fail.

## Follow a conversion rule

Use the [architecture overview](architecture/overview.md) to find
the owning crate. Trace a construct through the
[translation pipeline](architecture/translation.md). Identify which
characters belong to it, where its arguments end and which spaces
or comments belong to its neighbors.

Keep language-specific spelling in the adapters. When a new meaning
needs representation, update the [model](architecture/source-model.md),
both readers and writers, and the [comparison](architecture/verification.md)
in the same change. Include a parseable but wrong result in the
verifier tests. Document the supported form with its implementation.

## Workspace checks

Use stable Rust for builds, tests, Clippy and rustdoc. Run nightly
rustfmt for import grouping. From the workspace root, run
`cargo +nightly fmt --all -- --check` and `cargo test --locked --workspace`.
Check new dependencies against the workspace rules and run the
[CI checks](../../.github/workflows/ci.yml) before submitting.

## Exercise the library

Add independent counterparts to the [fixture suite](testing.md).
Run `cargo test --locked -p typtwin-tests`. Keep the original line
endings and final newline state. Deriving the expected output from
the converter would reproduce its mistakes in the test.

## Exercise the command

Run the library checks before connecting a feature to the CLI.
Then run the compiled command manually in a temporary directory.
Record the arguments, input, expected and actual output, diagnostics,
exit status and file effects for success and failure.

After the manual run, cover those cases in the CLI harness with
`cargo test --locked -p typtwin-cli --test cli`. Compare document bytes
directly and reserve snapshots for terminal presentation.

## Publish a documentation page

Link the page from the [documentation index](../README.md) and add
its path to `web/src/docs/navigation.ts`. The same list drives page
discovery and the sidebar. Run the [browser checks](testing.md#browser-checks)
to verify links and the search index. Keep internal proposals outside
the list.

## Check optional dependencies

Run `cargo test --locked -p typtwin --no-default-features` and
`cargo test --locked -p typtwin --features project`. These builds
exercise the standalone library and the configured conversion API
separately. The browser binding needs only the first.
