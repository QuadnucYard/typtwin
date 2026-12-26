// --- notation-typ exact no-eol ---
#let tau = $tau$
#let total = $tau_i$
#total $total(x) + tau$
// LaTeX:
// | \newcommand{\TsfGHEGBHF}{\ensuremath{\tau}}
// | \newcommand{\total}{\ensuremath{\TsfGHEGBHF_{i}}}
// | \total{} $\total(x) + \TsfGHEGBHF$
// --- missing-value no-eol ---
// Error: E_UNSUPPORTED @ "offset"
#let rate = $offset$
// --- signed-formula exact no-eol ---
#let change = $-5$
#change $change + 2$
// LaTeX:
// | \newcommand{\change}{\ensuremath{-5}}
// | \change{} $\change + 2$
