// --- rounding exact ---
$floor(x)$, $ceil(x)$ and $round(x)$
// LaTeX: $\left\lfloor x\right\rfloor$, $\left\lceil x\right\rceil$ and $\left\lfloor x\right\rceil$

// --- distance exact no-eol ---
$ norm(x) = abs(x-3) $
// LaTeX: \[\left\|x\right\| = \left|x-3\right|\]

// --- nested-delimiters exact no-eol ---
$ceil(abs(x) / 2)$
// LaTeX: $\left\lceil\frac{\left|x\right|}{2}\right\rceil$

// --- empty-norm no-eol ---
// Error: E_ARITY @ ")"
$norm()$

// --- leading-variable exact no-eol ---
$floor(x+y) + ceil(a_i)$
// LaTeX: $\left\lfloor x+y\right\rfloor + \left\lceil a_{i}\right\rceil$
