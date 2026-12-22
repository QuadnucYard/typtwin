# Implementation guide

The Rust library converts in-memory fragments. It owns diagnostics and
decides whether a result is safe to return. The CLI owns argument
handling, filesystem access and terminal output. Browser integration
uses the same library.

Read concrete syntax without execution. Account for the original UTF-8
bytes and retain enough location information to explain problems in the
author's source. Keep language-specific parsing and spelling decisions
in their adapters.

Emit the other language and read it back independently. Check meaning
and order at the boundaries that matter to an edit. For instance, a
fraction must retain its numerator and denominator even when they look
alike. A symbol in a formula need not form a complete arithmetic
expression.

Add structure as a real conversion needs it. Record decisions about
individual spellings in the current reference when they ship.

See [verification](test-harness.md).
