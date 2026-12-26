# Developer guide

For an integration, start with the [Rust API](api/rust.md). For a
conversion change, follow the [contribution workflow](contributing.md)
and use the [architecture overview](architecture/overview.md) to find
the owning crate.

## Trace a fragment

1. The [source model](architecture/source-model.md) connects bytes to
   editable items and maps emitted text back to its author.
2. The [translation pipeline](architecture/translation.md) reads the
   source, writes the other language and reads that output independently.
3. [Verification](architecture/verification.md) checks coverage and
   compares what both readers recovered.

Use the [test runner](testing.md) to check an independently authored
pair in both directions.

For an ambiguous label, trace the literal key through
[resolution](architecture/resolution.md) before changing a writer.

## Browser integration

The [browser API](api/wasm.md) adapts the same library for JavaScript.
Check diagnostic positions with multibyte text before highlighting
a source range in an editor.

## Configured projects

Follow [project conversion](architecture/projects.md) for the
optional manifest API. It separates logical pairing in the library
from physical file access in the caller.
