# Editable document fragments

An author should be able to edit either a Typst fragment or its LaTeX
counterpart. A small edit should have a small, predictable effect. Keep
the main document, layout and dependencies under the author's control.

Convert only the selected source. Preserve text, structure, grouping,
comments and whitespace, including line endings. Where the target cannot
express a spelling choice, explain the change at its source. Report
unsupported input without returning a partial conversion. An author may
explicitly choose to omit identifiable unsupported constructs and receive
a warning for each loss.

Keep the result editable. Do not evaluate Typst, expand TeX macros or
inline external files. Verify what can be recovered from the output.
Rendering and checking the complete document remain separate tasks.

See the [implementation guide](implementation.md) and
[delivery sequence](milestones.md).
