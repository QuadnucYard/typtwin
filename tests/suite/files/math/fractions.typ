// --- fractions exact no-eol ---
$frac(1.25 + x, frac(y, z + 2))$
// LaTeX:
// | $\frac{1.25 + x}{\frac{y}{z + 2}}$

// --- decimal-operand no-eol ---
// Warning: W_CANONICAL @ "frac(0.5, n)"
$frac(0.5, n)$
// LaTeX: $\frac{0.5}{n}$
// Typst: $0.5 / n$
// --- addition exact no-eol ---
$x + y$
// LaTeX: $x + y$
// --- fraction-missing-argument no-eol ---
// Error: E_ARITY @ ")"
$frac(x)$
// --- empty-denominator no-eol ---
// Error: E_ARITY @ ")"
$frac(5, )$
// --- fraction-simple exact no-eol ---
$x / y$
// LaTeX: $\frac{x}{y}$
// --- alternate-letters exact no-eol ---
$a / b$
// LaTeX: $\frac{a}{b}$
// --- revised-numerator exact no-eol ---
$z / y$
// LaTeX: $\frac{z}{y}$
// --- fraction-in-markup exact no-eol ---
= Ratio $x / y$
See $a / b$ and $c / d$.
// LaTeX:
// | \section{Ratio $\frac{x}{y}$}
// | See $\frac{a}{b}$ and $\frac{c}{d}$.
// --- numeric-operand exact no-eol ---
$5 / y$
// LaTeX: $\frac{5}{y}$
// --- attendance exact ---
= Attendance $18 / 25$
The share of first visits was $n / 25$.
// LaTeX:
// | \section{Attendance $\frac{18}{25}$}
// | The share of first visits was $\frac{n}{25}$.
// --- fraction-display exact no-eol ---
$ x / y $
// LaTeX: \[\frac{x}{y}\]
// --- display-count exact ---
The fraction $5 / y$ is
$ 5 / y $
// LaTeX:
// | The fraction $\frac{5}{y}$ is
// | \[\frac{5}{y}\]
// --- asymmetric-display no-eol ---
// Error: E_UNSUPPORTED @ "$ x / y$"
$ x / y$
// --- nested-counts exact ---
#let visits = $80$
#let days = $10$
= Average $#visits / #days$
$ frac(#visits / #days, 2) $
// LaTeX:
// | \newcommand{\visits}{\ensuremath{80}}
// | \newcommand{\days}{\ensuremath{10}}
// | \section{Average $\frac{\visits}{\days}$}
// | \[\frac{\frac{\visits}{\days}}{2}\]
// --- unknown-denominator no-eol ---
// Error: E_UNRESOLVED @ "missing"
$frac(1, frac(x, #missing))$
