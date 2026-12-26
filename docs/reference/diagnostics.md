# Diagnostics

Each diagnostic includes a code, severity, message, suggested remedy
and a half-open UTF-8 byte range in the original source. An empty
range can mark a missing token at the end of the file.

`E_UNSUPPORTED` and `E_UNKNOWN_COMMAND` block unsupported constructs.
`E_ARITY` reports an incomplete argument. `E_COVERAGE` indicates
unaccounted bytes. `E_TARGET_PARSE` and `E_CHANGED` block outputs
that could not be read or did not match the input.

Opting into `Drop` allows the reader to omit a whole delimited
construct, such as a Typst loop or a simple LaTeX document class
declaration. Each `W_DROPPED` marks the complete loss. Unknown
command arity, broken syntax and failed verification still block
the entire result.

`E_AMBIGUOUS` marks the second occurrence of a heading label.

`E_IMPORT` marks an import in standalone input. The converter never
opens a second file to determine the names in scope. Dropping the
import could change the meaning of later expressions.

`E_NAME` identifies an invalid or noncanonical declaration name.
`E_UNRESOLVED` marks a use without a visible declaration. For
`E_NAME_COLLISION`, the primary range points to the conflict and the
related range identifies the earlier declaration. `E_MODE` reports a
value used in the wrong context or a citation in a standalone fragment.

`W_CANONICAL` locates a spelling that changes on return while preserving
the structure of the input.

## Project diagnostics

`E_CONFIG` marks an invalid manifest setting and `E_MISSING` identifies
a selected stem without an input. `E_TEMPLATE` reports a missing,
duplicate or misplaced helper. `E_TARGET` identifies an external include
without a matching registration. `E_AMBIGUOUS` also covers a reference
with competing targets and a label that conflicts with a citation.

In project mode the primary path is relative to the input root.
Configuration errors point into the manifest. A related range can
belong to the shared definitions file.
