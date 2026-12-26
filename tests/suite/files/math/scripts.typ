// --- scripts exact no-eol ---
$x_i^(1.5 + n) + y^2 + z_0.25$
// LaTeX:
// | $x_{i}^{1.5 + n} + y^{2} + z_{0.25}$
// --- exponent-first exact no-eol ---
$x^n_i$
// LaTeX: $x^{n}_{i}$
// --- repeated-subscript no-eol ---
// Error: E_UNSUPPORTED @ "i_j"
$x_i_j$
// --- next-index exact no-eol ---
$x_(i+1)^2$ and $x_i^(-1)$
// LaTeX: $x_{i+1}^{2}$ and $x_{i}^{-1}$
// --- digit-boundaries exact no-eol ---
$x^2y$ and $x^(2)3$ and $x^(i)2$
// LaTeX: $x^{2}y$ and $x^{2}3$ and $x^{i}2$
// --- redundant-group no-eol ---
// Warning: W_CANONICAL @ "(i)"
$x_(i)^2$
// LaTeX: $x_{i}^{2}$
// Typst: $x_i^2$
// --- empty-script no-eol ---
// Error: E_ARITY @ ")"
$x_()$
// --- implicit-subscript-call no-eol ---
// Warning: W_CANONICAL @ "f(b)"
$a_f(b)$
// LaTeX: $a_{f(b)}$
// Typst: $a_(f(b))$
// --- explicit-script-boundaries exact ---
$a_(f(b))$ and $a_(f)(b)$
$a^(i)(b)$ and $a_i (b)$
// LaTeX:
// | $a_{f(b)}$ and $a_{f}(b)$
// | $a^{i}(b)$ and $a_{i} (b)$
// --- numeric-index-before-parens exact no-eol ---
$a_2(b)$ and $a^23(b)$
// LaTeX: $a_{2}(b)$ and $a^{23}(b)$
// --- evaluated-ratios exact no-eol ---
$f(x)^2 / g(y)$ and $a / x_(i)(b)$
// LaTeX: $\frac{f(x)^{2}}{g(y)}$ and $\frac{a}{x_{i}}(b)$
// --- mismatched-call no-eol ---
// Error: E_UNSUPPORTED @ "(b]"
$a_f(b]$
// --- script-fractions exact no-eol ---
$x^(1 / 2) = sqrt(x)$ and $x^frac(a + b, 2)$
// LaTeX: $x^{\frac{1}{2}} = \sqrt{x}$ and $x^{\frac{a + b}{2}}$
