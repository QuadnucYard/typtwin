# Command line

Run `typtwin convert [FILE]` to translate one UTF-8 fragment to the other
language. A `.typ` file selects Typst and a `.tex` file selects LaTeX.
For other filenames, supply `--from typst` or `--from latex`. A conflicting
extension and language stop the command before it opens the file.

Omit `FILE` or pass `-` to read standard input. Supply `--from typst`
or `--from latex` in either case. A named file takes precedence over
piped input. The command never searches for configuration files.

Standard output contains the verified translation, including the original
final newline state. The CLI sends [diagnostics](diagnostics.md) to
standard error. It reads only the selected input and leaves it unchanged.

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
