# Round trips

The converter preserves physical layout, including indentation,
blank lines, trailing spaces, mixed line endings and the absence
of a final newline. It checks every input byte and reads the target
back before releasing it.

An explicit omission is irreversible. Verification still checks
the full remaining text, including gaps on either side of each
omission. Keep the original file to recover omitted content.
