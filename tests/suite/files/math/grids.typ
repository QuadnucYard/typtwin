// --- grids-typ exact no-eol ---
$
  y &= cases(
    x & "if" x > 1,
    1 & "otherwise",
  ) \
  z &= 5.
$
// LaTeX:
// | \[\begin{aligned}
// |   y &= \begin{cases}
// |     x & \text{if} x > 1\\
// |     1 & \text{otherwise}\\
// |   \end{cases} \\
// |   z &= 5.
// | \end{aligned}\]
// --- extra-cell no-eol ---
$
// Error: E_UNSUPPORTED @ "&"
  y &
$
