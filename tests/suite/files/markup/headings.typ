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

// --- excessive-depth no-eol ---
π
// Error: E_UNSUPPORTED @ "===="
==== Four
// --- empty-heading no-eol ---
Intro
// Error: E_ARITY @ "="
=
