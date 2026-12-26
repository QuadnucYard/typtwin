# Customize conversion

## Choose a fraction style

Use **Fraction style** in the [playground](playground.md) to control
the Typst spelling of [fractions](../reference/math.md#fractions).
Choose `auto` to use a slash for simple terms and a call for compound
operands. Use `frac` for explicit calls throughout or `slash` for
slashes with grouping where needed.

Start from LaTeX to inspect the resulting Typst. Starting from Typst
instead shows where the selected style would change the return
spelling. A warning identifies the original fraction.

## Decide how to handle unsupported input

Use the default strict policy when checking whether the full fragment
survives. If you explicitly allow omissions, review each `W_DROPPED`
at its [source location](../reference/diagnostics.md). Save the
original before using that output. A normalization only changes a
spelling. An omission removes content.

## Set options on the command line

For a single file, `--typst-fraction-style` accepts the same three
values. Use `--latex-compat` only with a template that supplies the
[five delimiter commands](../reference/templates.md#delimiter-macros).
Set the same options when converting back. The [command reference](../reference/cli.md)
also explains how to opt into omissions for a single input.

In the browser, **Template macros** controls delimiter spelling
independently of fraction style and the policy for omissions.

## Keep project settings together

Put `typst_fraction_style` and `latex_compat` at the top level of the
[manifest](../reference/configuration.md). The same file controls both
directions. Project conversion always uses strict input handling.

List bibliography entries in `citation_keys`. Check that the generated
LaTeX uses `\cite` for those keys and `\autoref` for document references.

## Register template operations

Place top-level settings and arrays before the first registration
table. Otherwise TOML associates them with that table. Declare one
`[[math_function]]` per supported argument count and give each
signature a distinct LaTeX command.

For a helper declared in the shared Typst module, also add the exact
`[[template]]` mapping. Set `text = true` for a literal string helper.
Use separate registrations for [math calls](../reference/templates.md#math-calls).

For an external figure or table, use `[[float]]` with the paired paths,
kind and scope. A direct [image](../reference/markup.md#images) needs
no float registration. Preview from each side and check that only the
selected wrappers appear. Compile the full document to check the
external bodies and template commands.
