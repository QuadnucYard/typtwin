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

## Reference ownership

Collect labels and uses from the authored structure while checking
each file. Finish the index once every selected buffer has passed.
A unique owner supplies a source path and the exact byte range of the
label key. A use with two candidate owners blocks the batch, even if
one owner is in the same section.

`Batch::references` also reports declared citations and external
keys. A key without an owner in the selection stays external. This
keeps references to the main document editable without scanning it.

## Preview

The CLI resolves both roots relative to the manifest. It rejects
linked components and compares open file identities to detect two
selected paths to the same physical file. Existing counterparts
receive the same checks.

After verifying the inputs, preview accumulates a unified diff in
memory. It releases the diff only after the last counterpart has
been read. A missing empty file needs addition headers even though
there are no lines to compare.

## Fresh export

The destination starts in the caller's working directory. The CLI
resolves its existing ancestors and compares the whole path with each
protected tree in both directions. It checks for existing contents
before creating parent directories.

The writer rechecks each parent and stages a complete file beside
its destination. Publishing refuses to replace an existing entry.
A validation error writes nothing. A later filesystem error can leave
earlier files in the export. See the [CLI rules](../../reference/cli.md#project-exports).

## External bodies

Registration checks compare resolved float paths with both sides of
every selected pair. A fragment owns the [wrapper and caption](../../reference/templates.md#figures-and-tables).
The index visits references inside the caption and records the
wrapper's label. The external body supplies no source buffer, labels
or exported bytes.
