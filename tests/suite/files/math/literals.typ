// --- literals exact no-eol ---
$1.25+01.20=2.45$ and $-$, $+$, $=$, $x +$, $= y$.
// LaTeX:
// | $1.25+01.20=2.45$ and $-$, $+$, $=$, $x +$, $= y$.

// --- punctuation exact ---
$*$ and $a*b$ and $a!; b$
// LaTeX: $*$ and $a*b$ and $a!; b$
// --- ambiguous-name no-eol ---
// Error: E_UNSUPPORTED @ "total"
$total$
// --- sample-size exact ---
= Sample size $n$
We counted $120$ items. Each group held $n / 3$.
$ 40 $
// LaTeX:
// | \section{Sample size $n$}
// | We counted $120$ items. Each group held $\frac{n}{3}$.
// | \[40\]
// --- variable-and-value exact no-eol ---
#let k = $5$
Compare $k$ with $#k$.
// LaTeX:
// | \newcommand{\TsfGGL}{\ensuremath{5}}
// | Compare $k$ with $\TsfGGL$.
