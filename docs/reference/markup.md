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
can appear later or live outside the fragment. No other files are
opened. A bibliography citation cannot be inferred from a key.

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
