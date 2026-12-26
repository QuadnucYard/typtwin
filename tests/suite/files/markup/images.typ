// --- images-typ exact no-eol ---
#image("art/sample.pdf") #image("missing.jpg", width: 50%)
// LaTeX:
// | \includegraphics{art/sample.pdf} \includegraphics[width=0.5\linewidth]{missing.jpg}
// --- bad-width no-eol ---
// Error: E_UNSUPPORTED @ "width: 0%"
#image("sample.png", width: 0%)
// --- shadowed-image no-eol ---
#let image = [Logo]
// Error: E_NAME_COLLISION @ "#image("sample.png")"
#let badge = [#image("sample.png")]
