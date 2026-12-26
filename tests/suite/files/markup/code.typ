// --- underscores exact ---
`x_1`
// LaTeX: \texttt{x\_1}
// --- unclosed no-eol ---
// Error: E_UNSUPPORTED
`x
// --- raw-content-value exact no-eol ---
#let tag = [`a_b`]
`x[0]` and #tag
// LaTeX:
// | \newcommand{\tag}{\texttt{a\_b}}
// | \texttt{x[0]} and \tag{}
