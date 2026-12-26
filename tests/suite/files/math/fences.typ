// --- fences exact no-eol ---
$f(x) + [a + b] = {y}$
// LaTeX:
// | $f(x) + [a + b] = \{y\}$
// --- square-and-curly exact no-eol ---
$A[x] = {x, y}$
// LaTeX:
// | $A[x] = \{x, y\}$
// --- square-mismatch no-eol ---
// Error: E_UNSUPPORTED
$x[b)$
