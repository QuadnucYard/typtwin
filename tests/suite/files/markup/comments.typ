// --- own-lines exact no-eol ---
// = hidden heading
= Visible
  // $unclosed


Body
//
//|bar
//!bang
// LaTeX:
// | % = hidden heading
// | \section{Visible}
// |   % $unclosed
// |
// |
// | Body
// | %
// | %!|bar
// | %!!bang

// --- nested-block exact no-eol ---
  /* draft

  /* nested */
  #let hidden = $1$
  */
//|ordinary

Body
/* end */
// LaTeX:
// | %|  /* draft
// | %|
// | %|  /* nested */
// | %|  #let hidden = $1$
// | %|  */
// | %!|ordinary
// |
// | Body
// | %|/* end */

// --- inline-block no-eol ---
// Error: E_UNSUPPORTED @ "/* note */"
π /* note */ after
// --- incomplete-block no-eol ---
// Error: E_UNSUPPORTED @ "/* /* nested */"
/* /* nested */
// --- trailing-text no-eol ---
// Error: E_UNSUPPORTED @ "// note"
π // note
