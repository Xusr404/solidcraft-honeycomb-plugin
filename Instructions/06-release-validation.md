# Step 6 — Validate and package the release

Apply [Shared instructions](00-shared-instructions.md).

Complete release validation for the final implementation.

1. Add meaningful packaged-plugin cases for the new geometry workflows using SolidCraft's plugin test harness.
2. Run Rust tests, build the WASM component, validate it, package the ZIP, and run `plugin check` against the actual release package.
3. Run `plugin test` with `--require-cases` where supported.
4. Verify desktop dialogs, preview, picking, cancellation, and installation when a desktop session is available.
5. Verify persistence, native parameter rebuilds, transaction rollback, and one-step undo/redo.
6. Update README.md, docs/LIMITATIONS.md, examples, and release notes to describe actual implemented behavior.
7. Update the plugin version consistently.

Deliver the installable ZIP, its location and hash, a concise verification report, and any remaining limitations. Leave publishing a release to a separate request.
