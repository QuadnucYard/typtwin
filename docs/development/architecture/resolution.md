# Resolution and identity

## Label keys

A label belongs to its heading. The resolver checks literal keys
within each fragment. Repeating a key makes its target ambiguous,
so the second declaration receives `E_AMBIGUOUS`. Text inside an
inline raw span cannot introduce a label.

A standalone reference can point forward or name a target outside
the fragment. Preserve its key in both cases. Opening other files
to discover a target would enlarge the selected input.
