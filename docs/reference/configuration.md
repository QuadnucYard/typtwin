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
| `definitions` | String array | Empty array |
| `fragments` | String array | At least one content stem |

A stem pairs a `.typ` and a `.tex` file by relative path without the final
extension. Process the fragments in array order.

Roots and stems use relative paths with nonempty, slash-separated
components. Use only ASCII letters, digits, hyphens and underscores.
Reserved device names such as `CON` and `LPT1` are invalid.

Roots must be distinct and cannot contain each other. Stems must be
unique. The root-level stems `main`, `layout` and
`template` are reserved. Comparisons ignore ASCII case.

## Conversion settings

Set `latex_compat` to `true` to use
[template delimiter commands](math.md#delimiter-functions).
The default is `false`. Set `typst_fraction_style` to `"auto"`,
`"frac"` or `"slash"` to choose the
[return spelling](math.md#fractions). The default is `"auto"`.

## Section names

Local commands carry a `TsfL` prefix and encode the section stem and
local name on opposite sides of a `Z` separator. Each section can use
its own declarations without making them visible to other sections.
