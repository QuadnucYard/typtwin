# Source model

A `Fragment` keeps the original buffer, the spans that cover it and
an ordered `Markup` body. Each view answers a different question.
The spans account for bytes. The body describes what the writer
must preserve when moving between languages.

## Locating text

Each `Span` borrows its bytes from an immutable `Arc<str>` snapshot
through a half-open UTF-8 byte range. Two reads of identical text
create separate snapshots. Check `same_source` before joining spans.
`slice` takes absolute offsets, even on a smaller span, and rejects
a split character or a range outside the current span.

A reader records the tokens and gaps in source order. Only leaves
participate in [coverage](verification.md#coverage). Including the
parent alongside its children would count the same bytes twice.
A final newline belongs to the buffer and has no implicit replacement.

## Mapping output to input

`Emission::copy` associates verbatim text with its input span.
`push` associates generated syntax with the construct that needs it.
Each nonempty write records the new end offset and its source owner.
To locate an error, `origin` finds the first end beyond the failing
byte, falling back to the last owner at end of input.

`omit` records a warning without inserting bytes. The omitted span
still belongs to the source partition, so the diagnostic can identify
exactly what the author would lose.

## Markup boundaries

Each `Item` has an enclosing span and a `Kind`. A heading owns its
depth and title. The line ending following it stays with the outer
markup. Adjacent text can share one span only when the original ranges
touch. This preserves indentation and blank lines across parser token
boundaries.

## Mathematics

An equation owns an ordered sequence of terms. Numeric spelling,
spaces and punctuation remain observable, including a sign next to
a number. A reader can preserve a sequence without evaluating it or
requiring a complete arithmetic expression.

A visible pair of delimiters stays part of the sequence. A fraction
owns two ordered arguments. Each script owns its marker and argument,
including the information needed to reconstruct grouping. The writer
can change argument delimiters while the verifier checks the same
boundaries on both sides.

An aligned display also records rows and cells. A cell boundary matters
even when concatenating two cells would produce identical text.

## Joined tokens

Several copied terms can form a single token in the other language.
`joined_origin` recovers the whole input range only when the token
covers complete, adjacent copies from one snapshot. A generated
delimiter or a gap invalidates that proof. This keeps an error on
one name from absorbing unrelated source.

## Reconstructed imports

The Typst writer finishes the body before choosing the import's line
ending. `Emission::prepend` shifts existing output offsets and assigns
the new header its own origin. The source locations remain unchanged.
