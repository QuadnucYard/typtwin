// --- roots exact no-eol ---
$sqrt(1.5 + x^2)$
// LaTeX:
// | $\sqrt{1.5 + x^{2}}$
// --- root-of-ratio exact no-eol ---
$sqrt(x_i^2 / 10)$
// LaTeX: $\sqrt{\frac{x_{i}^{2}}{10}}$
// --- empty-root no-eol ---
// Error: E_ARITY @ ")"
$sqrt()$
// --- square-tile exact ---
#let area = $144$
The side is $sqrt(#area)$. Each half measures
$ sqrt(#area) / 2 $
// LaTeX:
// | \newcommand{\area}{\ensuremath{144}}
// | The side is $\sqrt{\area}$. Each half measures
// | \[\frac{\sqrt{\area}}{2}\]
// --- shadowed-function no-eol ---
#let sqrt = $1$
// Error: E_NAME_COLLISION @ "sqrt(x)"
$sqrt(x)$
