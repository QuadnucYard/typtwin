// --- links-typ exact no-eol ---
See~@first.
= New <first>
// LaTeX:
// | See~\autoref{first}.
// | \section{New}\label{first}
// --- external-key exact no-eol ---
See @part:outside_2.
// LaTeX: See \autoref{part:outside_2}.
// --- duplicate-local-label no-eol ---
= First <same>
// Error: E_AMBIGUOUS @ "same"
= Second <same>
