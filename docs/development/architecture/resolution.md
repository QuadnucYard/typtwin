# Resolution and identity

## Label keys

A label belongs to its heading. The resolver checks literal keys
within each fragment. Repeating a key makes its target ambiguous,
so the second declaration receives `E_AMBIGUOUS`. Text inside an
inline raw span cannot introduce a label.

A standalone reference can point forward or name a target outside
the fragment. Preserve its key in both cases. Opening other files
to discover a target would enlarge the selected input.

## Declaration order

Read each initializer with the names already in scope and register
the new [declaration](../../reference/definitions.md) afterward.
A use inside a heading, style or list item sees the same earlier
declarations as the surrounding markup.

`Scope` indexes each declaration by its spelling in the language
being read. A declaration keeps its span for collision reports and
a binding shared by its uses. Reading the translation builds a second
scope. The [verifier](verification.md) checks which binding a use
denotes even if two initializers have identical contents.
