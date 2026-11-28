# Step 3 — Add bounded honeycomb perforation

Apply [Shared instructions](00-shared-instructions.md).

Add a new **Perforate Plate** workflow using the native `solid.cell_grid` command.

Keep the existing hexagon sketch/solid generator available as its own workflow. Prefer a separate plugin entry if it produces a clearer supported native dialog.

## Requirements

- Let users select the target body and the closed sketch profile(s) defining the perforation field.
- Support hexagonal cells initially.
- Expose cell size, web thickness, rotation, and cut depth or through-all.
- Expose boundary handling supported by the actual command, using clear labels.
- Support internal profile loops as exclusion regions where the host supports it.
- Expose a border/clearance control only where its geometric meaning is correct. Do not present Cell Grid's whole-cell margin as a universal border control.
- Use native expression-driven feature inputs wherever supported.
- Preserve all unrelated bodies and features.
- Make one invocation one undoable operation.
- Provide preview through the host's existing mechanism.

Read the actual `solid.cell_grid` schema before implementing argument mapping. Respect its maximum cell count; surface actionable errors without silently changing the user's dimensions or dropping requested geometry.

Do not build downstream dependencies on unstable Cell Grid cut-face names.

## Verification

Verify a rectangular field, a nonrectangular field, an internal keep-out, rotated cells, finite-depth and through-all cuts, multiple bodies, invalid inputs, cancellation, undo/redo, and parameter rebuilds. Compare measured geometry with expected results.

Update packaging and documentation.
