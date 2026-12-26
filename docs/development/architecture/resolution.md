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

## Reversible names

When a Typst spelling cannot serve directly as a control word, encode
the name and keep the binding intact. On LaTeX input, decode the
candidate, reapply the naming rule and check the result against the
authored command. The [naming rules](../../reference/definitions.md#names)
leave exactly one spelling for each declaration.

## Math uses

The resolver checks the usage context as well as the name. An explicit
integer reference in math must name an integer. Referencing it as prose
produces `E_MODE`. A bare letter in the same equation stays a variable.
The scope also guards built-in names so a declaration cannot silently
change the meaning of a call.

A formula binding also participates in bare math name lookup. Its
initializer can use a symbol of the same name because the declaration
has yet to enter scope. Later uses resolve to the new binding.

## Project scope

Standalone, shared and section-local declarations have different
module identities. `Project::translate` gives each section a copy
of the verified shared scopes. Sibling sections can reuse a local name
because each LaTeX spelling includes its section stem. A declaration
that hides an imported name identifies both files in the diagnostic.

## Reference ownership

The [project index](projects.md#reference-ownership) resolves uses
after gathering all selected labels. This ordering permits a forward
reference across sections. Name lookup still follows declaration
order within each scope.
