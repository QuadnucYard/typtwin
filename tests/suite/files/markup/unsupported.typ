// --- unsupported-statement no-eol ---
π
// Error: E_UNSUPPORTED @ "#for"
#for i in (1, 2) [Hello]

// --- omit-loop drop no-eol ---
Before
// Warning: W_DROPPED @ "#for i in (1, 2) [Hello]"
#for i in (1, 2) [Hello]
After
// LaTeX:
// | Before
// |
// | After
// Typst:
// | Before
// |
// | After

// --- standalone-import no-eol ---
// Error: E_IMPORT @ "#import"
#import "names.typ": *
$#limit$
