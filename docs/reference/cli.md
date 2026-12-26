# Command line

Run `typtwin convert [FILE]` to translate one UTF-8 fragment to the other
language. A `.typ` file selects Typst and a `.tex` file selects LaTeX.
For other filenames, supply `--from typst` or `--from latex`. A conflicting
extension and language stop the command before it opens the file.

Omit `FILE` or pass `-` to read standard input. Supply `--from typst`
or `--from latex` in either case. A named file takes precedence over
piped input. The command never searches for configuration files.

## Output

By default, the command writes the verified translation to standard
output, preserving the final newline state. Use `-o FILE`, `--output FILE`
or `--out FILE` to create a file in an existing directory. Use `-o -`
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
