# Project configuration

Use one TOML manifest for both directions. Unknown fields are errors.
Resolve the roots relative to the manifest and each stem relative to
its language root. Parsing never opens a file.

## Required fields

| Key | Type | Constraint |
|---|---|---|
| `version` | Integer | `1` |
| `typst_root` | String | Directory of Typst sources relative to the manifest |
| `latex_root` | String | Separate LaTeX directory relative to the manifest |
| `definitions` | String array | Empty or one shared stem |
| `fragments` | String array | At least one content stem |

A stem pairs a `.typ` and a `.tex` file by relative path without the final
extension. typtwin processes the shared file first, then fragments in
array order. Imports and images never expand this selection.

Roots and stems use relative paths with nonempty, slash-separated
components. Use only ASCII letters, digits, hyphens and underscores.
Reserved device names such as `CON` and `LPT1` are invalid.

Roots must be distinct and cannot contain each other. Stems must be
unique across both arrays. The root-level stems `main`, `layout` and
`template` are reserved. Comparisons ignore ASCII case.

## Conversion settings

Set `latex_compat` to `true` to use
[template delimiter commands](math.md#delimiter-functions).
The default is `false`. Set `typst_fraction_style` to `"auto"`,
`"frac"` or `"slash"` to choose the
[return spelling](math.md#fractions). The default is `"auto"`.

## Shared definitions

The optional definitions file contains declarations, whitespace and
whole-line comments. Each Typst section begins with a wildcard import
of that module using its exact relative path and forward slashes.
The import owns one line ending matching the first in the remaining
body, or LF for a body without a line ending. The body must be nonempty.

The LaTeX main document loads the shared definitions. Each fragment
retains symbolic uses without copying the definitions. Local commands
carry a `TsfL` prefix and encode the section stem and local name on
opposite sides of a `Z` separator. Local names cannot shadow shared
names or leak into a sibling section.

## Citations

List bibliography identifiers in the optional `citation_keys` array.
Those keys pair Typst references with `\cite`. Other keys pair with
`\autoref`. The LaTeX reader checks the command against the same list.
A label cannot reuse a citation key. Keep the bibliography outside the
selection.

## Reference targets

A label can appear earlier or later in the same file or in another
selected file. A reference with two selected owners blocks the batch,
even if one is in the referring file. Keys without a selected label or
citation entry stay external. Conversion never searches unselected files.

## Registrations

Repeat the table header for each entry you need.
Use distinct LaTeX command names without the leading backslash.
Avoid reserved commands and the `Tsf` prefix.

### `[[math_function]]`

| Required key | Value |
|---|---|
| `typst` | Function name of at least two ASCII letters |
| `latex` | Unique command name of at least two ASCII letters |
| `arity` | Integer from 1 through 3 |

Register each Typst name and arity pair once, with its own LaTeX
command. Built-in functions and symbols are reserved.
Each LaTeX argument uses its own braced group. Separate Typst arguments
with a comma and one space. Nested calls own their own separators.
Definitions stay in the surrounding templates. No command is expanded.

A derived formula may apply a registered unary function in Typst
code to one inline equation. An extra group inside `\ensuremath`
preserves that boundary in LaTeX. The return trip restores the
outer function in code mode and the operand in math mode.

### `[[template]]`

| Key | Value |
|---|---|
| `source` | Required exact shared function declaration, including `#let` and excluding the final line break |
| `latex` | Required control word of at least two ASCII letters |
| `text` | Optional boolean, default `false`. Enables one literal string argument in markup |

Select a definitions file and keep declaration names and commands unique
across templates. Text helpers cannot double as math functions.
The source must parse as a complete closure on its own lines.
Require the declaration exactly once in shared definitions before use.
LaTeX uses `\TsfRequire` with the external command name. The template
provides this check and the operation itself. Conversion restores the
exact configured source in reverse without evaluating the closure.

Register each math overload separately. A text call accepts a single
literal string made of ASCII letters, digits, plus, hyphen or comma.
