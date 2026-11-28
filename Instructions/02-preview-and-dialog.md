# Step 2 — Preview and improve the existing dialog

Apply [Shared instructions](00-shared-instructions.md).

Improve the current creation workflow while preserving its geometry behavior.

1. Verify that the current editing entry works with SolidCraft's host-provided live preview. Do not invent a separate preview engine or API.
2. Verify preview isolation: changing inputs or cancelling must not add features, user parameters, saved plugin data, or undo entries to the real design.
3. Check that preview and final execution produce equivalent geometry.
4. Replace technical dropdown values with friendly displayed titles while keeping existing machine values compatible.
5. Add a suitable Model ribbon placement using the supported manifest slots.
6. Add a packaged, theme-compatible SVG icon if supported and practical.
7. Improve field descriptions, units, defaults, and validation messages.

Keep the existing XY workflow and parameter names compatible. Do not claim that schema forms support dynamic fields, conditional visibility, or other UI behavior unless verified.

Run relevant checks and update user documentation to explain preview behavior.
