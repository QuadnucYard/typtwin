# Convert in the browser

Open the playground and edit either pane. The last edit selects the
source language. Wait for the conversion status before switching
sides. The worker uses a local WebAssembly module. Once the page and
module have loaded, editing works offline.

If a conversion fails, correct the source. The other pane retains
the last result. Retry a failed module download without reloading.

Select a diagnostic to jump to its source. For a name collision,
**First declared here** selects the earlier definition. Copy a current result
with the button above its pane. Copying an outdated translation
is disabled until the input passes verification.

Use **Fraction style** to choose the generated Typst notation.

Turn on **Template macros** if your LaTeX template defines the five
[delimiter commands](../reference/math.md#delimiter-functions).
This changes how LaTeX is read and written. Your last edited pane stays
the source when you change a setting.

**Drop unsupported** can permanently omit content. Inspect each
warning and keep the original. The reduced result is read-only.
You can copy it, but cannot edit it back over the complete source.
Turn the switch off to restore strict checking.

Pause the preview to inspect an edit. Focus either pane to take over.
Replay asks before replacing your draft. With reduced motion enabled,
the complete sample appears immediately.
