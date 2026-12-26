# Converting files

Choose a UTF-8 fragment and an unused destination in an existing
directory. Keep the original open so you can compare both versions.

Run `typtwin convert chapter.typ` to preview LaTeX on standard output.
To keep the verified result, run
`typtwin convert chapter.typ -o chapter.tex`. Use a fresh path for the
return trip with `typtwin convert chapter.tex -o returned.typ`.
Compare the return with the original and review any warnings before
editing either version.

For input from another program, pass `--from typst` or `--from latex`
and omit the filename. You can still write the result to a new file
with `-o`. Shell redirection can truncate a destination before the
converter starts, so use `-o` when the file must stay untouched on
failure.

See the [command reference](../reference/cli.md) for exit statuses
and the policy for unsupported input.

For shared definitions and references between files, see
[Working with projects](working-with-projects.md).
