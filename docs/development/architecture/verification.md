# Verification

`typtwin-verify` depends on the shared model. It checks the work of
both language adapters without calling either writer.

## Coverage

For each read, `coverage` starts at byte zero. Every leaf must belong
to the current snapshot, contain at least one byte and start at the
end of its predecessor. The last end must equal the buffer length.
An empty input therefore has no leaves.

A gap, overlap or foreign snapshot produces `E_COVERAGE` at the
first boundary that cannot be justified. Repeating the same text
does not make two locations interchangeable.

## Structural comparison

`compare` visits the siblings of each owner in order. It compares
retained text byte for byte. A deliberate omission can put two
previously separate runs next to each other. The comparison consumes
both runs in order, without widening either span over the omitted
bytes. An extra space, missing sibling or changed line ending causes
`E_CHANGED`.

## Testing the checks

Construct an incorrect target that still parses. Alter one boundary
at a time and assert the diagnostic code and its original range.
A separate test should exercise the valid pair in both directions.
This catches agreement between a faulty reader and writer.

For a heading, keep every word but move part of the following text
into the title. Comparing the title separately from its surrounding
siblings detects that change.

For a fraction, exchange distinct operands and check that comparison
fails. Then change only the [fraction notation](../../reference/math.md#fractions)
and check the expected warning. Slash and call syntax can encode the
same numerator and denominator.

For declarations, give two names identical bodies and redirect one
use to the other name. [Identity](resolution.md) distinguishes the
two bindings even when a reader would see the same rendered text.

## Imports

A shared wildcard import has no line in the LaTeX fragment.
The verifier checks that the configured module path and the body
can reproduce the header, including its terminator. A missing or
inconsistent header blocks the batch with `E_IMPORT`.
