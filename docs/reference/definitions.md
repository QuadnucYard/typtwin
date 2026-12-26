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

## Names

Start a name with an ASCII letter. Continue with ASCII letters,
digits or hyphens. The name `frac` is reserved. Names that would
collide with a LaTeX command, start with `Tsf`, contain a digit or
hyphen, or consist of one letter receive a reversible `TsfG` spelling.

Keep the encoded command consistent throughout the file. The LaTeX
reader checks that converting the decoded name again gives the same
spelling. This prevents two different commands from silently becoming
the same Typst name.

## Integer values

An inline equation containing only ASCII digits declares an
[integer](math.md#integer-declarations). Leading zeros are significant.
Use the name after a hash in math. A bare letter remains a letter.
Parenthesize the name after the hash when an adjacent character
would otherwise extend the identifier.

## Formula values

A [formula](math.md#formula-declarations) uses an inline equation as
its body. Give it a name of at least two ASCII letters without digits
or hyphens. Write that name directly in math and prefix it with a
hash in prose. LaTeX wraps both integer and formula bodies in
`\ensuremath`. Parentheses following a formula use stay visible.

An initializer can use a built-in symbol with the same spelling as
the new formula. The new binding takes effect after the initializer.

## Shared definitions

A [configured project](configuration.md#shared-definitions) can
supply one shared module. Shared declarations use global spellings.
A local LaTeX command starts with `TsfL` and includes its section's
stem. Moving a local declaration to another file changes its identity.
A local name cannot hide a shared declaration.

The Typst section imports the shared module. The LaTeX main document
loads the corresponding definitions before the sections that use
them. Generated sections keep their uses symbolic.

## Derived formulas

A registered unary function can also wrap an inline equation in
Typst code. Keep the extra grouping inside `\ensuremath` when editing
its LaTeX definition. The group distinguishes a derived initializer
from a function call inside the equation.
