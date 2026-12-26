// --- named-content exact no-eol ---
#let ship = [Atlas]
#let route = [#ship and $x_i$]
= #route <part:route>
#ship's log, #ship! #ship.
// LaTeX:
// | \newcommand{\ship}{Atlas}
// | \newcommand{\route}{\ship{} and $x_{i}$}
// | \section{\route{}}\label{part:route}
// | \ship{}'s log, \ship{}! \ship{}.

// --- missing-name no-eol ---
// Error: E_UNRESOLVED @ "ship"
π #ship.
// --- content-in-math no-eol ---
#let ship = [Atlas]
// Error: E_MODE @ "ship"
$#ship$
// --- unclosed-content no-eol ---
// Error: E_UNSUPPORTED @ "[open"
#let ship = [open
// --- missing-in-initializer no-eol ---
// Error: E_UNRESOLVED @ "missing"
#let route = [#missing]
// --- duplicate-name no-eol ---
#let ship = [Atlas]
// Error: E_NAME_COLLISION @ "ship"
#let ship = [Atlas]
