# Architecture

## Library crates

The public `typtwin` crate coordinates reading, emission and verification.
`typtwin-model` owns source snapshots, spans, diagnostics and the
ordered fragment. The `typtwin-typst` and `typtwin-latex` adapters read
concrete syntax and emit source. Neither executes the input.

`typtwin-verify` checks the source partition for each reader. It
compares the retained input against a strict read of the generated
text. Each emission records its origin so a readback failure points
into the author's buffer.

`typtwin-resolve` checks label uniqueness in each fragment.
