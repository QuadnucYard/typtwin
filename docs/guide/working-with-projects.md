# Working with projects

Use a project when several fragments share definitions or refer to
each other. The command line can preview changes in either direction
and export a fresh set of files. Both editable trees stay in place.

## Select the pairs

Create a `typtwin.toml` [manifest](../reference/configuration.md)
beside the two source trees. Set `version` to `1` and name the two
directories in `typst_root` and `latex_root`. Under `fragments`,
list the relative paths you want to pair without their `.typ` or
`.tex` extensions. Keep main documents and templates outside the list.

Set `definitions` to `[]` if the fragments are independent. To share
declarations, put the common file's stem in that array. Begin each
Typst fragment with the [shared import](../reference/configuration.md#shared-definitions)
and load the LaTeX definitions from your main document.

List bibliography keys in `citation_keys`. Other references may point
to a label in any selected file, including a later one. Give each
referenced label a unique key. A key with no selected target stays
available to the surrounding document.

## Preview the changes

Run `typtwin convert --config typtwin.toml --from typst` to compare
the verified translations with the LaTeX tree. Use `--from latex` to
review the reverse direction. The preview shows missing files as
additions. An empty diff means all selected counterparts match.

Review [diagnostics](../reference/diagnostics.md) on standard error.
Fix any errors in the named source and preview again. If a warning
reports a normalization, check how the source will look after a round
trip. A failure in any selected file withholds the entire diff.

## Export for review

Add `--out DIR` to the same command. Choose a new or empty directory
outside both roots and the project's `.typtwin` directory. A relative
destination starts in your working directory, even if the manifest
lives elsewhere.

The export contains every selected translation, including unchanged
files. Supply your own main document, template commands and external
[figure and table bodies](../reference/configuration.md#figures-and-tables).
Review the files before incorporating them into your editable tree.
If a write fails, check the [export rules](../reference/cli.md#project-exports)
and retry with a fresh destination.
