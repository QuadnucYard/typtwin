// --- nested exact ---
*Near _the bay_*
// LaTeX: \textbf{Near \emph{the bay}}
// --- open-strong no-eol ---
// Error: E_UNSUPPORTED @ "*open"
*open
// --- nested-uses exact no-eol ---
#let town = [Bay]
= *Near #town*
_See $x_i$~now._
// LaTeX:
// | \newcommand{\town}{Bay}
// | \section{\textbf{Near \town{}}}
// | \emph{See $x_{i}$~now.}
