# Project conversion

## Logical selection

[`Project::parse`](../api/rust.md#project-selection) reads a versioned
[manifest](../../reference/configuration.md) in memory. The TOML parser
retains source locations. Each pair records its stem, role, manifest
origin and paths relative to the two language roots.

The shared stem comes first, followed by fragments in manifest order.
`Project::paths` yields the same pairs in that order for both languages.
A caller can inspect the selection before opening any files. A valid
relative path still needs a filesystem identity check by the caller.

## Batch verification

`Project::translate` takes a map of source buffers keyed by relative
path. Missing buffers point into the manifest. Extra entries cannot
add files to the selection. For each section the common prefix of
its directory and the shared module path determines the relative
import.

First verify the shared file in both languages. Give each section its
own copy of the resulting [scopes](resolution.md#project-scope). A
failure in one section cannot leak partial definitions into another.
Source errors carry the path of the failing buffer. The API returns
a complete ordered batch only if the entire selection succeeds.
