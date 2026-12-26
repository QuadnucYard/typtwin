# Browser API

The `typtwin-wasm` package exposes `convert(from, source, fractionStyle,
dropUnsupported, latexCompat?)` after initialization. Pass `typst` or `latex` and a
fraction style of `auto`, `frac` or `slash`. Leave `dropUnsupported` false
for strict checking. Invalid control values throw a JavaScript exception.

Omit the fifth argument for paired LaTeX fences. Pass `true` to
select [template macros](../../reference/math.md#delimiter-functions).
This setting is independent of the loss policy.

On success, `ok` is true and the response contains `text` and `warnings`.
On failure, `ok` is false and only `errors` accompany it. The source
remains in the caller's buffer. Offsets use half-open UTF-16 code units
so a browser can select the right text even after an emoji.

Run `node web/scripts/wasm.mjs` with `wasm-pack` and the
`wasm32-unknown-unknown` target installed. The generated package in
`crates/typtwin-wasm/pkg` includes TypeScript declarations and the
workspace license. The output is local build material.
