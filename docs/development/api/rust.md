# Using the Rust library

Pass a `Language` and a UTF-8 string to `typtwin::translate_fragment`.
The other language is implicit. A successful `FragmentOutput` exposes
the verified string with `text()` and located warnings with `warnings()`.
On failure the error contains diagnostics and no translated text.

Use `translate_fragment_with_options` to select a different policy in
`TranslationOptions`. The default `UnsupportedPolicy::Error` blocks
unsupported syntax. Only choose `UnsupportedPolicy::Drop` when the
caller can surface every [warning](../../reference/diagnostics.md)
and retain the original input.

Set `TranslationOptions::typst_fraction_style` to select `Auto`, `Frac`
or `Slash`. The same policy controls the [return spelling](../../reference/math.md#fractions)
when translating an authored Typst formula.

Set `TranslationOptions::latex_compat` to `true` only when the template
supplies the [delimiter macros](../../reference/math.md#delimiter-functions).
That choice applies to the entire fragment and to verification. The
generated source is always read with `UnsupportedPolicy::Error`.

## Project selection

Enable the `project` feature and pass the original
[manifest](../../reference/configuration.md) to `Project::parse`.
For each language, `Project::root` gives the relative root and
`Project::paths` yields the paired paths in manifest order. The caller
checks filesystem aliases before reading. Manifest diagnostics refer
to byte ranges in the supplied TOML.

Pass `Project::translate` a source language and a `BTreeMap` keyed by
the relative input paths. Extra entries stay outside the conversion.
On success, `Batch::files` yields verified destination paths and
fragment outputs. On failure, diagnostics identify the selected input
or the missing manifest entry and the complete batch is withheld.

`Batch::references` lists authored uses in manifest order. Each
`Reference` gives the input path, key and half-open UTF-8 byte range.
`Target::Label` points to a selected source path and key range.
`Target::Citation` and `Target::External` leave ownership outside the
selected documents.
