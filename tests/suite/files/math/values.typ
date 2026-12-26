// --- standalone-declaration exact ---
#let k = $5$
// LaTeX: \newcommand{\TsfGGL}{\ensuremath{5}}

// --- symbolic-use exact no-eol ---
#let k = $5$
$#k$
// LaTeX:
// | \newcommand{\TsfGGL}{\ensuremath{5}}
// | $\TsfGGL$

// --- edited-value exact no-eol ---
#let k = $6$
$#k$
// LaTeX:
// | \newcommand{\TsfGGL}{\ensuremath{6}}
// | $\TsfGGL$

// --- undeclared-use no-eol ---
// Error: E_UNRESOLVED @ "k"
$#k$
// --- duplicate-binding ---
#let count = $1$
// Error: E_NAME_COLLISION @ "count"
#let count = $2$

// --- return-period exact ---
#let returnDays = $14$
Return within $#returnDays$ days.
// LaTeX:
// | \newcommand{\returnDays}{\ensuremath{14}}
// | Return within $\returnDays$ days.

// --- decimal-value exact no-eol ---
#let period = $1.5$
// LaTeX: \newcommand{\period}{\ensuremath{1.5}}

// --- scripted-value exact ---
#let rate = $12$
$#(rate)_i = #rate^2$ and $#(rate)-1$
// LaTeX:
// | \newcommand{\rate}{\ensuremath{12}}
// | $\rate_{i} = \rate^{2}$ and $\rate-1$

// --- unnecessary-name-group no-eol ---
#let days = $14$
// Warning: W_CANONICAL @ "(days)"
$#(days)^2$
// LaTeX:
// | \newcommand{\days}{\ensuremath{14}}
// | $\days^{2}$
// Typst:
// | #let days = $14$
// | $#days^2$

// --- unsupported-code-group no-eol ---
// Error: E_UNSUPPORTED @ "(days+1)"
$#(days+1)$
// --- adjacent-letter exact no-eol ---
#let rate = $007$
$#(rate)x$
// LaTeX:
// | \newcommand{\rate}{\ensuremath{007}}
// | $\rate{}x$
// --- import-without-project ---
// Error: E_IMPORT
#import "../defs.typ": *
$#k$
