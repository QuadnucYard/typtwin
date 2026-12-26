# Mathematics

A pair of dollar signs surrounds an inline formula. Inside it, letters,
digit runs, decimals and punctuation form an ordered list. A sign
remains separate from the digits that follow it. Leading zeros and
internal spaces survive the conversion. An operator can stand alone
or appear at either end of a list. Asterisks, exclamation points
and semicolons retain their spelling in both directions.

A spelling can be valid in its own language and still need a new
mapping. For instance, adjacent LaTeX letters can become a single
Typst name. If the target would change their identity, the converter
withholds the result. When adjacent terms form one unsupported
token, the diagnostic spans the complete run of copied terms.

## Display placement

One space inside each dollar delimiter selects a Typst display.
Its LaTeX counterpart uses `\[` and `\]`. Headings use inline math.

The alternative inline delimiters `\(` and `\)` return as dollar signs.
A `W_CANONICAL` warning points to the original formula.

## Symbols

The [symbol table](symbols.md) matches complete names, including case.
A function name used as a symbol can occur without an argument.
When a LaTeX control word would absorb the next letter, an empty
brace pair separates them. The return trip preserves the original
adjacency, including before a scripted letter or function call.

## Visible grouping

Parentheses, square brackets and visible set braces enclose a complete
math list. Keep both matching ends, with either no padding or one
space at each end. Set braces are escaped in LaTeX.

## Fractions

The `frac` call has two ordered arguments separated by a comma
and a space. Each corresponds to a separate braced argument in
`\frac`. Nested calls retain their own delimiters.

The Typst reader also accepts slash fractions. `Auto` uses a spaced
slash for simple terms and a call for compound operands. `Frac` uses
calls throughout. `Slash` uses parentheses where the operand would
otherwise change scope. A change in return spelling produces a
located warning for that fraction.

## Scripts

A base can own a subscript, a superscript or both in authored order.
The converter writes separate braced LaTeX arguments and groups
compound Typst scripts with parentheses. The current LaTeX reader
covers braced arguments. Other valid TeX script spellings are deferred.

One apostrophe adds a prime to the preceding atom. Any subsequent
parentheses stay visible. Repeated primes and combinations of primes
with scripts are deferred.

## Square roots

`sqrt` pairs with `\sqrt`. The radicand is a complete math argument
and can contain scripts and fractions.

## Alphabets and accents

`cal` and `bb` select `\mathcal` and `\mathbb`. The accents `hat` and
`tilde` use the same names in LaTeX. Each takes a single complete
argument. Nesting order survives conversion.

## Delimiter functions

The functions `abs`, `norm`, `floor`, `ceil` and `round` use paired
`\left` and `\right` delimiters. Absolute value uses single bars and
norm uses double bars. Rounding pairs a left floor with a right
ceiling. Keep a space between a delimiter control word and a following
letter.

When template macros are enabled, the paired LaTeX forms are `\abs`,
`\norm`, `\floor`, `\ceil` and `\round`. Each takes one braced argument.
Supply their definitions in the surrounding template. This option
selects the macro spelling for both reading and writing. It leaves
other functions and visible parentheses unchanged.

## Text inside a formula

A quoted literal and `op` with a quoted argument map to `\text`
and `\operatorname` respectively. Use letters, digits, commas, plus
and minus signs for these short literal names.

## Aligned displays

Put the opening and closing Typst dollars on separate lines. Within
a row, `&` marks the alignment point and a backslash before a newline
separates rows. LaTeX uses `aligned` inside display delimiters and
a double backslash between rows. Row indentation is preserved.

A multiline `cases` call pairs with a LaTeX `cases` environment.
Separate the value and condition on each row with one `&`. Typst
uses commas between rows and LaTeX uses double backslashes. A final
row separator stays present on both sides.

## Integer declarations

A top-level `#let` with an inline equation containing only digits
pairs with `\newcommand` and a body wrapped in `\ensuremath`. Leading
zeros survive. Refer to the name with `#` in Typst math and with its
control word in LaTeX. The [naming rules](markup.md#content-declarations)
also apply to integers.

Parenthesize the identifier after the hash where a subscript, digit
or minus sign would extend the name. A redundant pair returns without
the parentheses and produces a warning at the original group.

## Formula declarations

Other inline equations in a declaration retain their full expression
inside `\ensuremath`. Use a name of two or more ASCII letters. Within
math, write the name directly. In prose, use the same reference syntax
as for a content value. Parentheses after the name stay visible.

An initializer sees earlier declarations and built-in symbols. A
later use resolves to the new declaration, even if the initializer
was a built-in symbol with that spelling.
