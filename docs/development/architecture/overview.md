# Architecture

## Command line

The `typtwin-cli` crate selects a language and reads the file or stdin
once. It gives the library the full UTF-8 source and renders reports
against that same buffer. After verification, the CLI writes to stdout
or stages a complete file beside the destination and publishes it
without replacing an existing entry.

For a [configured project](../../guide/working-with-projects.md), the CLI
resolves the manifest directory, rejects physical aliases and supplies
only selected buffers to the library. Preview reads the counterparts
after batch verification and buffers the full diff before printing.
Export writes the complete selection under a separate root.

## Library crates

The public `typtwin` crate coordinates reading, emission and verification.
`typtwin-model` owns source snapshots, spans, diagnostics and the
ordered fragment. The `typtwin-typst` and `typtwin-latex` adapters read
concrete syntax and emit source. Neither executes the input.

`typtwin-verify` checks the source partition for each reader. It
compares the retained input against a strict read of the generated
text. Each emission records its origin so a readback failure points
into the author's buffer.

`typtwin-resolve` checks labels and resolves declarations in source order
on both sides. Each use shares its declaration's identity. The resolver
distinguishes content, integer and formula uses and checks that a local
name cannot silently change the meaning of a built-in operation.

The optional `project` feature uses `typtwin-project` to validate a
manifest and pair relative paths in memory. The public crate verifies
each translation with the shared definitions in scope. It indexes
labels and references across the selection before releasing a batch.
The browser binding uses only the single-fragment API.

## Dependency graph

The command line and browser binding call the public conversion API.
Both language adapters and the verifier depend on the source model.

```mermaid
flowchart LR
    Browser[Browser binding] --> API[typtwin]
    CLI[Command line] --> API
    API --> Typst[Typst reader and writer]
    API --> LaTeX[LaTeX reader and writer]
    API --> Verify[Verifier]
    API --> Resolve[Name and label resolver]
    API --> Project[Project selection]
    Typst --> Model[Source model]
    LaTeX --> Model
    Verify --> Model
    Resolve --> Model
    Project --> Model
```
