# Project conversion

## Logical selection

[`Project::parse`](../api/rust.md#project-selection) reads a versioned
[manifest](../../reference/configuration.md) in memory. The TOML parser
retains source locations. Each pair records its stem, manifest
origin and paths relative to the two language roots.

`Project::paths` yields the same pairs in that order for both languages.
A caller can inspect the selection before opening any files. A valid
relative path still needs a filesystem identity check by the caller.
