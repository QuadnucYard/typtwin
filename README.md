# typtwin

typtwin aims to translate editable document fragments between Typst
and LaTeX. The main document and its layout stay under your control.

See [Converting files](docs/guide/converting-files.md) for a first
round trip. Run `cargo run --locked -- convert --help` to see the
[command-line options](docs/reference/cli.md).

For paired trees, see [Working with projects](docs/guide/working-with-projects.md)
to preview changes and export selected files.

See the [documentation](docs/README.md) for supported syntax and verification
and the [license](LICENSE) for terms of use.

## Website

Use pnpm 12 in `web`. Run `pnpm install --frozen-lockfile` followed by
`pnpm dev`. The build uses the local [WASM package](docs/development/api/wasm.md).
