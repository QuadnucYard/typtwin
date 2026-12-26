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
