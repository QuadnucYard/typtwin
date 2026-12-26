// --- trailing-equals exact no-eol ---
$x =$
// LaTeX: $x =$
// --- trailing-plus exact no-eol ---
$x = 1 +$
// LaTeX: $x = 1 +$
// --- equivalent-ratios exact no-eol ---
$1 / 2 = 3 / 6$
// LaTeX: $\frac{1}{2} = \frac{3}{6}$
// --- symbols-and-spacing exact ---
Write $+$ and $=$ as symbols.
$x+y=z^2$ and $x  +  y = z = 0$
$ frac(a+b, 2)=c $
// LaTeX:
// | Write $+$ and $=$ as symbols.
// | $x+y=z^{2}$ and $x  +  y = z = 0$
// | \[\frac{a+b}{2}=c\]
// --- right-triangle exact ---
= Diagonal $d = sqrt(x^2 + y^2)$
The squared lengths satisfy
$ x^2 + y^2 = d^2 $
// LaTeX:
// | \section{Diagonal $d = \sqrt{x^{2} + y^{2}}$}
// | The squared lengths satisfy
// | \[x^{2} + y^{2} = d^{2}\]
// --- response-rate exact ---
#let replies = $18$
= Score $s = x_i^2$
With $n = 25$ invitations, the response rate is
$ r = #replies / n $
// LaTeX:
// | \newcommand{\replies}{\ensuremath{18}}
// | \section{Score $s = x_{i}^{2}$}
// | With $n = 25$ invitations, the response rate is
// | \[r = \frac{\replies}{n}\]
// --- average-after-returns exact no-eol ---
#let stock = $120$
The daily average is $frac(#stock + x - y, 7)$.
// LaTeX:
// | \newcommand{\stock}{\ensuremath{120}}
// | The daily average is $\frac{\stock + x - y}{7}$.
