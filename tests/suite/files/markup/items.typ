// --- items-typ exact no-eol ---
- _East_
  More
- Second
// LaTeX:
// | \begin{itemize}\item \emph{East}
// |   More
// | \item Second\end{itemize}
// --- nested-bullet no-eol ---
- First
// Error: E_UNSUPPORTED @ "- Inner"
  - Inner

// --- numbered exact ---
+ One
+ Two
// LaTeX:
// | \begin{enumerate}\item One
// | \item Two\end{enumerate}

// --- descriptions exact ---
/ Sea: Water
/ Land: Earth
// LaTeX:
// | \begin{description}\item[Sea] Water
// | \item[Land] Earth\end{description}
// --- script-in-list exact no-eol ---
- _East_
  More
- $x_i$
// LaTeX:
// | \begin{itemize}\item \emph{East}
// |   More
// | \item $x_{i}$\end{itemize}
