// --- unsupported-neighbor no-eol ---
// Error: E_UNSUPPORTED @ "&"
π 50% & 60%
// --- literal-percent exact no-eol ---
#let rate = [20%]
== Rise of 5% <part:rise>
// unchanged 5%
π #rate and 10%%.
// LaTeX:
// | \newcommand{\rate}{20\%}
// | \subsection{Rise of 5\%}\label{part:rise}
// | % unchanged 5%
// | π \rate{} and 10\%\%.
