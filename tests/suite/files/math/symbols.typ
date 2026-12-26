// --- symbols exact no-eol ---
$alpha + beta = pi$ and $sum$ and $sin x$
// LaTeX:
// | $\alpha + \beta = \pi$ and $\sum$ and $\sin x$
// --- standalone-operators exact no-eol ---
$sum$ and $=$ and $=sum+=$
// LaTeX: $\sum$ and $=$ and $=\sum+=$
// --- greek-letters exact no-eol ---
$alpha beta gamma delta theta lambda mu pi sigma omega$
// LaTeX: $\alpha \beta \gamma \delta \theta \lambda \mu \pi \sigma \omega$
// --- spaced-atoms exact no-eol ---
$top  quad ell backslash bot$ and $tau+nu$
// LaTeX: $\top  \quad \ell \backslash \bot$ and $\tau+\nu$
// --- longer-identifier no-eol ---
// Error: E_UNSUPPORTED @ "tauX"
$tauX$
// --- operators exact no-eol ---
$log(x) ln(x) exp(x) lim min max$ and $i in x$
// LaTeX: $\log(x) \ln(x) \exp(x) \lim \min \max$ and $i \in x$
// --- average exact ---
= Mean over $n$ observations
$ m = frac(sum_(i=1)^n x_i, n) $
// LaTeX:
// | \section{Mean over $n$ observations}
// | \[m = \frac{\sum_{i=1}^{n} x_{i}}{n}\]
// --- distinct-control-words exact no-eol ---
$product_(i=1)^n x_i$ and $integral_0^infinity$
// LaTeX: $\prod_{i=1}^{n} x_{i}$ and $\int_{0}^{\infty}$
// --- trigonometry exact no-eol ---
$sin(theta)^2 + cos(theta)^2 = 1$ and $tan(x)$
// LaTeX: $\sin(\theta)^{2} + \cos(\theta)^{2} = 1$ and $\tan(x)$
// --- case-sensitive-atoms exact no-eol ---
$tau_i / nu + rho^kappa$ and $Pi times Theta = pi times theta$
// LaTeX: $\frac{\tau_{i}}{\nu} + \rho^{\kappa}$ and $\Pi \times \Theta = \pi \times \theta$
// --- shadowed-greek-letter no-eol ---
#let tau = $4$
// Error: E_NAME_COLLISION @ "tau"
$tau_i$
// --- shadowed-symbol no-eol ---
#let sum = $2$
// Error: E_NAME_COLLISION @ "sum"
$sum_i$
