# Step 5 — Save instances and add explicit editing

Apply [Shared instructions](00-shared-instructions.md).

Add persistent generator instances and an explicit **Edit Pattern** workflow.

Use `storage@0.1` with a versioned `data_format`. Store a separate record for each generated instance, including its ID, mode, settings, parameter names, and stable native feature references.

## Requirements

- Save metadata in the same transaction as geometry.
- Preserve multiple independent patterns.
- Provide an explicit way to choose the instance to edit using verified host UI capabilities. Do not assume dynamic dropdowns or custom panels exist.
- Update existing native parameters when sufficient.
- Implement structural changes only through supported feature-editing commands.
- Never delete or recreate unrelated geometry.
- Detect missing or manually altered features before modifying anything.
- Refuse an unsafe edit with an actionable explanation.
- Preserve stored data across save/reopen and when the plugin is absent.
- Handle older stored formats deliberately and refuse writes to newer formats.
- Keep old designs without plugin metadata working.

For legacy patterns, support adoption only if identity can be established safely. Do not guess based solely on a sketch or body name.

Structural editing may have host limitations. Do not promise changes to row count, orientation, or topology unless they are implemented and verified safely.

This is explicit editing: do not claim the plugin automatically reruns on parameter changes.

## Verification

Verify independent edits, save/reopen, missing features, migration, undo/redo, rollback, and preservation of downstream features where supported.
