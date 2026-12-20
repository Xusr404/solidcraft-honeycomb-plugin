# Changelog

## 0.2.1

- Show live hexagon outlines before Run in the standard SolidCraft app. Preview bands use the same paths as the editable sketch output and are discarded with the scratch design.

## 0.2.0

- Add **Perforate Plate**, a separate workflow that creates a native SolidCraft Cell Grid cut on selected target bodies and same-sketch profiles.
- Support hexagonal cells, expression-driven size/web/rotation/depth, through-all cuts, cut direction, the host's whole/snap/free boundary modes, and nested keep-out profiles.
- Use Cell Grid's whole-cell clearance only with whole-cell boundary handling and surface the host's 250-cell limit without changing inputs.
- Add SolidCraft selection fields, Model ribbon placement, host-native edit preview, and packaged theme-compatible SVG icons.
- Add optional honeycomb placement on a selected exact planar face through a native associative sketch attachment; preserve XY as the default workflow.

## 0.1.0

- Generate a continuous honeycomb grid across one or more selected straight-edged regions in an open sketch.
- Set hexagon size, spacing, orientation, rotation, grid anchor, and X/Y offsets.
- Keep only complete cells or trim cells at the boundary. Set an optional inset to leave a border.
- Edit the size and gap of complete cells through SolidCraft's Parameters panel.
- Preview the pattern on SolidCraft builds that support plugin sketch previews.
