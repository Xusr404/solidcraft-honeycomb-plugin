# Shared agent instructions

You are improving the existing SolidCraft Honeycomb & Hexagon Generator.

Work in the current repository. Read applicable AGENTS.md instructions, README.md, docs/LIMITATIONS.md, plugin.json, and the Rust source before making changes.

Target the installed SolidCraft version, currently 0.45.0. Verify its actual command schemas and plugin capabilities instead of assuming the documentation or this prompt is perfectly current.

Preserve the existing native sketch and optional extrusion workflow, including numbered parameter groups, collision protection, expression-driven dimensions, and one-step undo.

Use public SolidCraft commands and plugin interfaces only. Keep permissions minimal. Retain commands@0.1 if sufficient; upgrade the WIT only when required.

Implement each requested stage completely. Make routine decisions independently. Ask only when a missing decision materially changes the intended product.

Do not replace working code wholesale, add unrelated dependencies, or implement future SolidCraft proposals as if they already existed.

For modeling changes, verify geometry and rebuild behavior—not merely successful command responses. Use meaningful cases covering dimensions, volume, placement, body counts, undo, failure rollback, and save/reopen where applicable.

Use the real packaged WASM guest for integration checks when the toolchain is available. Clearly distinguish packaged-plugin tests from direct command tests. Never report an unperformed test as passed.

After each stage, report:

- What changed and how the user operates it.
- What was verified and the results.
- Any remaining limitations or blocked checks.
