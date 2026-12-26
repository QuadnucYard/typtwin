// --- slash exact no-eol ---
$1.25 / 2.5$
// LaTeX:
// | $\frac{1.25}{2.5}$

// --- compact no-eol ---
// Warning: W_CANONICAL @ "x/y"
$x/y$
// LaTeX: $\frac{x}{y}$
// Typst: $x / y$
// --- grouped-ratio no-eol ---
// Warning: W_CANONICAL @ "(a) / (b)"
$(a) / (b)$
// LaTeX: $\frac{a}{b}$
// Typst: $a / b$
// --- compact-precedence no-eol ---
// Warning: W_CANONICAL @ "b/c"
$a+b/c=d$
// LaTeX: $a+\frac{b}{c}=d$
// Typst: $a+b / c=d$
// --- nested-left no-eol ---
// Warning: W_CANONICAL @ "a/b/c"
// Warning: W_CANONICAL @ "a/b"
$a/b/c$
// LaTeX: $\frac{\frac{a}{b}}{c}$
// Typst: $frac(a / b, c)$
// --- empty-group no-eol ---
// Error: E_ARITY
$(a) / ()$
// --- simple-call no-eol ---
// Warning: W_CANONICAL @ "frac(a, b)"
$frac(a, b)$
// LaTeX: $\frac{a}{b}$
// Typst: $a / b$
// --- grouped-numerator no-eol ---
// Warning: W_CANONICAL @ "(x + y) / 2"
$(x + y) / 2$
// LaTeX: $\frac{x + y}{2}$
// Typst: $frac(x + y, 2)$
// --- nested-denominator exact no-eol ---
$frac(a, b / c)$
// LaTeX: $\frac{a}{\frac{b}{c}}$
