# Step 4 — Add placement on a selected planar face

Apply [Shared instructions](00-shared-instructions.md).

Extend the existing hexagon sketch/solid generator with optional placement on a selected planar face, while retaining the current XY default.

1. Use supported native selection fields.
2. Inspect the picked face and establish the correct sketch-local coordinate system using public commands.
3. Generate all hexagons, offsets, and rotation in that local coordinate system.
4. Define and document a consistent origin and extrusion direction.
5. Reject unsupported nonplanar faces with a clear message.
6. Preserve native attachment and parametric behavior wherever the host supports them. Do not bake a world-space approximation and describe it as associative.

Verify placement on horizontal, vertical, and tilted planar faces, including a face on a transformed component. Check normals, offsets, rotation, and extrusion direction using geometry measurements.

If reliable associative placement is unavailable through the public interface, implement only the verified subset and state its limitations explicitly.
