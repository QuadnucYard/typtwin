# Definitions and scope

## Values

A declaration introduces a name for subsequent uses. Its initializer
can refer to earlier declarations. Keep the declaration and its uses
in the same order when editing. A later declaration cannot satisfy
a forward use.

For a [content value](markup.md#content-declarations), put nonempty
inline markup in brackets after the Typst assignment. Use the name
with a leading hash in prose or a title. In LaTeX the declaration
uses `\newcommand` and the use ends in `{}`. Those braces keep the
next space independent of the control word.

Two names can have the same body. Each use keeps its own declaration
so a change to one body leaves the other uses alone. A duplicate
declaration produces a [diagnostic](diagnostics.md) with both sites.
