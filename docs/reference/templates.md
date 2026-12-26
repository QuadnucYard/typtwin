# Templates and external files

The main document supplies layout, package imports and asset search
paths. The converter handles editable fragments without loading a
preamble or executing template code.

## Images

The LaTeX template must provide `\includegraphics`. Check the relative
[image path](markup.md#images) in both build environments. A percentage
width becomes a fraction of `\linewidth`, so the surrounding column
or container determines the displayed size. Conversion neither opens
the image nor checks whether the file exists.

## Document references

Provide the LaTeX commands used by the selected markup, including
`\autoref` for document references. Check the full build for unresolved
targets outside the fragment. An unchanged key can still refer to a
missing label in the surrounding document.

## Delimiter macros

The default [delimiter functions](math.md#delimiter-functions) use
paired fences. With template compatibility enabled, define `\abs`,
`\norm`, `\floor`, `\ceil` and `\round` as single-argument commands.
Keep the same setting when reading LaTeX. This option affects only
these delimiters. Roots and fractions keep their standard syntax.

## Math calls

Each [math registration](configuration.md#registrations) pairs a Typst
name and argument count with a LaTeX control word. Supply the actual
operations in the two templates. Use a separate braced LaTeX group
for every argument, including a nested call. The reverse translation
uses the command to recover the expected number of arguments.

## Shared helpers

A `[[template]]` entry associates a complete shared Typst declaration
with a LaTeX command. Keep `source` in sync with the declaration,
including internal whitespace. The LaTeX counterpart uses `\TsfRequire`
to name the command. Supply both the check and the command in the
template. The converter reconstructs the configured declaration on
return without evaluating its body.

A text helper accepts one literal string. A math helper also needs
a signature for each supported argument count. The mapping allows
a call to retain its arguments even when its implementation differs
between the two templates.

## Figures and tables

A [float registration](configuration.md#figures-and-tables) pairs
external bodies. Resolve the Typst include relative to its fragment
and the LaTeX input relative to the LaTeX root. Keep both bodies
outside the selection. The generated wrapper retains its label and
editable caption, including references inside the caption.

Supply the external files separately when building from an export.
A successful preview only verifies the registered wrapper and its
contents. It cannot confirm that an external body exists or renders.
