// --- heading-and-body exact no-eol ---
= One
Body
// LaTeX:
// | \section{One}
// | Body

// --- all-levels exact ---
= One

First paragraph.

== Two
We don't stop.
=== 三
// LaTeX:
// | \section{One}
// |
// | First paragraph.
// |
// | \subsection{Two}
// | We don't stop.
// | \subsubsection{三}

// --- attached-labels exact no-eol ---
= One <part:one>

== Rates data <rate_2>
=== End <part:last-week>
Done.
// LaTeX:
// | \section{One}\label{part:one}
// |
// | \subsection{Rates data}\label{rate_2}
// | \subsubsection{End}\label{part:last-week}
// | Done.

// --- detached-label no-eol ---
= One
// Error: E_UNSUPPORTED @ "<key>"
<key>
// --- two-labels no-eol ---
// Error: E_UNSUPPORTED @ "<first>"
= One <first> <second>
// --- excessive-depth no-eol ---
π
// Error: E_UNSUPPORTED @ "===="
==== Four
// --- empty-heading no-eol ---
Intro
// Error: E_ARITY @ "="
=
// --- labels-with-scripts exact no-eol ---
= One <part:one>

== Rates $x_i$ <rate_2>
=== End <part:last-week>
Done.
// LaTeX:
// | \section{One}\label{part:one}
// |
// | \subsection{Rates $x_{i}$}\label{rate_2}
// | \subsubsection{End}\label{part:last-week}
// | Done.
