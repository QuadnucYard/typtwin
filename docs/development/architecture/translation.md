# Translation pipeline

Both directions enter through the [Rust API](../api/rust.md).
The source language chooses the first reader. The destination language
chooses the writer and the reader that checks its output.

```mermaid
flowchart LR
    Input[Authored bytes] --> Read[Read and check coverage]
    Read --> Resolve[Resolve authored names]
    Resolve --> Emit[Emit target text]
    Emit --> Parse[Read target strictly]
    Parse --> Bind[Resolve generated names]
    Bind --> Compare[Verify retained structure]
    Compare --> Output[Release text and warnings]
```

## Reading the source

The language adapter classifies syntax and records the intervening
text. The library checks [source coverage](verification.md#coverage)
before it asks a writer to emit anything. With explicit permission,
a reader can mark a complete unsupported construct for omission.
An uncertain boundary blocks the conversion.

## Reading the result

The target reader receives the emitted text with the strict policy.
It has no access to the first reader's decisions. The library uses
the [origin map](source-model.md#mapping-output-to-input) to report
a target parse error in the authored buffer. If the failing output
has no mapped owner, the diagnostic covers the input.

[Verification](verification.md) compares the recovered structure
with the retained input. A failed check returns diagnostics and
withholds the generated text. A successful result keeps warnings
separate from the translated bytes.

## Return spelling

A successful comparison can still leave more than one way to spell
a construct. The adapter reports a [normalization](../../reference/diagnostics.md)
against the authored range when returning through the other language
would change that spelling. The [fixture runner](../testing.md)
checks the declared return text and whether another pass is stable.

## Resolution on each side

The library [resolves names](resolution.md) after reading each side.
A writer uses the binding found by the first pass. The target reader
must recover the same identity from the emitted spelling using its
own scope. A successful parse alone cannot show that an edit to a
declaration would still affect the same uses.

For a [configured batch](projects.md), both passes start each section
with their respective verified shared definitions. A failed conversion
cannot publish a partial scope to the next section.
