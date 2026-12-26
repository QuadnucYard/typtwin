# Project conversion

## Logical selection

[`Project::parse`](../api/rust.md#project-selection) reads a versioned
[manifest](../../reference/configuration.md) in memory. The TOML parser
retains source locations. Each pair records its stem, manifest
origin and paths relative to the two language roots.

`Project::paths` yields the same pairs in that order for both languages.
A caller can inspect the selection before opening any files. A valid
relative path still needs a filesystem identity check by the caller.

## Batch verification

`Project::translate` takes a map of source buffers keyed by relative
path. Missing buffers point into the manifest. Extra entries cannot
add files to the selection. Each [section scope](resolution.md#project-scope)
starts empty, so a sibling's definitions cannot affect a translation.

Source errors carry the path of the failing buffer. The API returns
a complete ordered batch only if the entire selection succeeds.
