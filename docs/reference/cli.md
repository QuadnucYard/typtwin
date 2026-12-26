# Command line

Run `typtwin convert [FILE]` to translate one UTF-8 fragment to the other
language. A `.typ` file selects Typst and a `.tex` file selects LaTeX.
For other filenames, supply `--from typst` or `--from latex`. A conflicting
extension and language stop the command before it opens the file.

Pass `-` to read standard input, or omit `FILE` when piping a fragment.
Supply `--from typst` or `--from latex` in either case. A named file
takes precedence over piped input. Use `-` to force fragment mode in
a project directory.

## Project previews

Use `typtwin convert --from typst --config MANIFEST` to preview the
selected LaTeX changes. Use `--from latex` for the reverse direction.
With no file or redirected input, the command looks for `typtwin.toml`
in the current directory. An explicit manifest takes precedence over
a pipe. Project settings come from the [manifest](configuration.md).
Projects always reject unsupported content. The math and unsupported
input flags below apply to standalone fragments.

The command validates the entire selection before sending a unified
diff to stdout. Missing counterparts appear as additions. Unchanged
trees produce an empty diff. No source or counterpart is written.
Selected inputs and existing counterparts must be separate regular
files. Links in the selected paths are rejected.

## Project exports

Add `--out DIR` to export the verified files to a new or empty
directory. Relative destinations start in the working directory.
With no positional input, `--out DIR` also selects the default
manifest when one exists, even if the command inherits a pipe.
Use `-` as the input or `-o FILE` with a pipe to convert a fragment.

The output must be separate from both roots and the manifest's
`.typtwin` directory. Export never copies the main documents,
templates or referenced assets. `-o -` keeps preview mode.

Validation failures leave the destination untouched. Each file is
published without replacing an existing entry. An I/O failure during
export can leave earlier files in the new tree.

## Fragment output

By default, the command writes the verified translation to standard
output, preserving the final newline state. Use `-o FILE`, `--output FILE`
or `--out FILE` to create a file in an existing directory. With
`--out`, name the input explicitly inside a project. Use `-o -`
to select standard output explicitly.

The CLI sends [diagnostics](diagnostics.md) to standard error. It leaves
the input unchanged and refuses to replace any existing destination,
including a symbolic link. See [Converting files](../guide/converting-files.md)
for a workflow that keeps both versions editable.

## Math options

`--typst-fraction-style auto|frac|slash` selects the generated Typst
[fraction notation](math.md#fractions). The default is `auto`.
`--fraction-style` is a shorter spelling of the same option.

Enable `--latex-compat` when the LaTeX template supplies all five
[delimiter macros](math.md#delimiter-functions). Leave it off for
paired fences. This choice also determines how LaTeX input is read.

## Unsupported input

The default `--unsupported error` blocks the translation. With
`--unsupported drop` the converter can omit a complete unsupported
construct and issue a located warning for each loss. Keep the original
file. Malformed syntax, uncertain boundaries and verification failures
still block output.

## Exit status

| Status | Meaning |
| --- | --- |
| `0` | Success, possibly with warnings |
| `2` | Invalid arguments, invalid UTF-8 or rejected source |
| `3` | Failed input or output operation |
