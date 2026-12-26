# Markup

Use plain Unicode prose and whitespace that both languages read
as text. Characters active in the target require a supported mapping.

A percent sign in Typst prose becomes `\%`. The nonbreaking space
`~` keeps its neighbors in both languages.

A Typst backslash before whitespace maps to a LaTeX double backslash.
Keep the following whitespace. Optional spacing arguments are outside
this mapping.

Whole-line `//` comments become `%` comments. Their payload stays
opaque. An extra `!` escapes an initial `!` or `|` in the payload.

Whole-line Typst block comments can nest. Each physical line becomes
a LaTeX comment starting with `%|` at column zero, including blank lines.
Keep the indentation after that marker. An incomplete block, a missing
marker or active text after the closing delimiter blocks conversion.

## Headings

One to three equals signs followed by one space map to `\section`,
`\subsection` and `\subsubsection`. A title must contain inline text.

A trailing label separated by one space belongs to the heading.
In LaTeX place `\label` immediately after its title. Keys are unique
within the fragment.

Use `@` references or `\autoref` with a literal key. The target
can appear later or live outside the fragment. Standalone conversion
opens no other files. In a project, use [citation keys](configuration.md#citations)
to distinguish bibliography entries from document references.

## Inline markup

Strong and emphasized spans map to `\textbf` and `\emph`. A span
may contain another span with its own delimiters.

Single-backtick raw text maps to `\texttt` with escaped underscores.
Keep the payload to printable ASCII, single spaces and characters
that stay inert inside the target argument.

## Lists

Consecutive hyphen items map to `itemize`. Use one space after
each marker. Indented continuations stay inside the preceding item.
Nested lists and custom markers are deferred.

Plus markers select `enumerate` with consecutive automatic numbers.

A slash marker introduces a term followed by a colon and a space.
Its `description` item uses a bracketed label. Use letters, digits,
spaces and hyphens for literal terms.

## Images

A literal `#image` call pairs with `\includegraphics`. The source keeps
the relative path. Conversion never opens or copies the image. Use
slash-separated names containing ASCII letters, digits, underscores
or hyphens with a `.png`, `.jpg`, `.jpeg` or `.pdf` extension.

An optional integer `width` from 1% to 100% maps to the corresponding
fraction of `\linewidth`. Omit it on both sides for natural size.

## Content declarations

See [Definitions and scope](definitions.md) for the rules shared by declarations.

A top-level `#let` can bind a nonempty bracketed inline value. Its
LaTeX counterpart uses `\newcommand` with two braced arguments.
Use a hash before the name in Typst prose and finish a LaTeX use
with `{}` to preserve the next space.

Declare names before use. A body can refer to earlier definitions.
Equal bodies keep separate names, so editing one declaration leaves
all uses intact. Start a name with an ASCII letter and continue
with ASCII letters, digits or hyphens. The built-in `frac` is reserved.

Short names, reserved LaTeX commands, names beginning with `Tsf` and
names containing digits or hyphens use an encoded control word. Its
`TsfG` prefix is followed by two letters per byte, each from A to P.
Other names keep their spelling. The reverse direction checks that the
encoding is canonical.
