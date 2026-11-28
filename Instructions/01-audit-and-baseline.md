# Step 1 — Audit and establish a baseline

Apply [Shared instructions](00-shared-instructions.md).

Audit this repository and establish a verified baseline before adding features.

1. Inspect the current manifest, WIT, geometry generation, parameter naming, packaging script, and existing tests.
2. Query the installed SolidCraft version and relevant command schemas.
3. Verify support for:
   - Host-provided plugin previews.
   - `x-solidcraft-selection` fields.
   - Creating sketches on selected planar faces or planes.
   - `solid.cell_grid`.
   - `storage@0.1` and storage commands.
   - Editing native parameters and timeline features.
   - CLI `plugin check` and `plugin test`.
4. Build and check the existing package if the toolchain is available. Run existing tests and establish representative geometry baselines.
5. Produce a concise capability matrix: supported by the host, already implemented by this plugin, and proposed implementation.

Separate implementation limitations from host limitations. Identify compatibility risks, including Cell Grid's cell limit and lack of stable names for its cut faces.

Do not add new product features in this stage. Fix baseline build problems only when their cause is clear and the change is necessary for subsequent work.
