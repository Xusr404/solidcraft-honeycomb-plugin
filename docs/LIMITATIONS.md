# Limitations and verification

The plugin keeps the original **Honeycomb** sketch-line generator and adds a separate **Perforate Plate** edit entry. Both use the `craft:plugin@0.1.0` guest interface and `commands@0.1`; no storage, file, or app permissions are requested.

The grouped/conditional dialogs, declaration-order fields, and orientation pictures require SolidCraft 0.51.2 or newer (`min_host_version` is set accordingly). The following packaged verification is historical evidence for the earlier implementation; it is not desktop UI acceptance for the revised dialogs.

## Perforate Plate

- The entry accepts selected bodies and closed profiles from one sketch. The host's profile reference includes the sketch id, so the plugin rejects a field selection that mixes sketches rather than guessing which sketch the native feature should use.
- For an internal keep-out, select the filled profile region around the loop. The nested loop is already part of that native profile and Cell Grid excludes it. Do not also select the interior region as another field: that asks Cell Grid to perforate the keep-out region too.
- The command supports hexagonal cells, expression-capable size, web, rotation, and depth, through-all, positive/negative/symmetric cut direction, and Cell Grid's `whole`, `snap`, or `free` boundary modes. Labels in the dialog explain the native behavior.
- The **Whole-cell clearance** input maps to Cell Grid's `margin`. This input only means a minimum distance between cells and every field/keep-out edge when **Whole cells inside field** is selected. It is not a general outside plate border.
- Cell Grid's per-feature cell limit is host-owned. The plugin surfaces the host's reported count, limit, and guidance without rewriting dimensions or creating a substitute. A separate plugin-owned sketch-generation path budget is not the Cell Grid limit.
- The cut faces created by Cell Grid do not have stable names. Avoid downstream features that reference those faces by name.
- Sheet metal bodies are not supported by Cell Grid; the host directs users to `sheet.perforate` instead.

## Host behavior versus plugin behavior

SolidCraft 0.45.0 documents automatic preview for `effect: "edit"` plugin entries. The host reruns the same entry on a scratch design as fields or the design change, shows the result in the viewport, and discards the scratch state. With Preview on, this does not commit features, parameters, plugin data, selection changes, or undo entries. Cancel discards the dialog; Run commits one successful invocation as one undo step. Perforate Plate declares no separate preview code, and the manifest requests no storage or file access.

The `solidcraft-cli plugin test` checks the packaged WebAssembly guest through SolidCraft's plugin runner; it is not a desktop dialog test. The desktop app disconnected during this verification run. Therefore the actual on-screen preview, changing an input, cancelling, preview-vs-Run viewport geometry, and desktop undo/redo were not manually exercised here. The scratch-preview description above is the 0.45.0 host contract; do not interpret it as a visual UI test result.

Honeycomb 0.2.1 was tested in the unmodified SolidCraft 0.67.1 desktop app. A selected 60 × 40 mm sketch profile showed complete and clipped yellow outlines before Run, and increasing cell size from 10 mm to 14 mm redrew them. Cancel left four boundary curves and no parameters. Run produced editable sketch curves and two parameters with no preview bodies, and one Undo restored the rectangle. Preview geometry follows the sketch plane with a small lift to clear the profile highlight. Face previews were checked through the CLI on horizontal, vertical, tilted, and transformed faces, including an inset case.

The Model ribbon slot, `x-solidcraft-selection`, `oneOf` display titles, and packaged theme-aware SVG icons are checked by `solidcraft-cli plugin check`. A host check confirms the declarations are accepted; visual rendering of the two icons and dropdown labels still needs desktop confirmation.

## Verification performed

- Rust unit tests and the release `wasm32-unknown-unknown` build.
- `wasm-tools` component conversion, validation, and WIT target check.
- `solidcraft-cli plugin check` on the packaged ZIP.
- `solidcraft-cli plugin test --require-cases` on the packaged ZIP, including both entries, rectangular and trapezoid fields, a nested keep-out, rotated free-boundary cells, finite-depth and through-all cuts, selected-body isolation, expression-driven inputs, and the Cell Grid cell-limit failure.
- Saved plugin-test results reopened and measured with `solidcraft-cli eval`. For the 100 × 80 × 10 mm plate fixtures, the base volume is 80,000 mm³ and the bounding box is unchanged by the cuts:

  | Case | Measured result | Geometry check |
  | --- | ---: | --- |
  | Rectangular, 10 mm cells / 2 mm web, through-all | 53,153.212 mm³; 1 body | 31 complete hexagonal through-cuts; same bbox |
  | Trapezoid field, 10 mm / 2 mm, 2 mm finite depth | 76,709.103 mm³; 1 body | Partial-depth removal; same bbox |
  | Rectangular field with 20 × 20 mm nested keep-out | 59,215.390 mm³; 1 body | 24 whole cells cut; fewer cells than the field without the keep-out |
  | Trapezoid field, 30° rotation and free boundary | 55,253.612 mm³; 1 body | Trimmed rotated edge cells; same bbox |
  | Two-body design, Body1 selected | 133,153.212 mm³; 2 bodies | Body1 is 53,153.212 mm³; unselected Body2 stays 80,000 mm³ |
  | Parameterized finite-depth cut, then `cell_diameter` changed from 10 to 8 mm | 74,630.642 → 74,568.289 mm³ | Reopened feature recomputed with no timeline error |

In the historical packaged check, the 80 × 60 mm field requested 5,323 cells and the then-tested host reported its 250-cell maximum with a suggestion to increase cell size or reduce the field. The plugin test expects the host's `command_failed` response and no parameter rewrite. This records that test's host response, not a hardcoded current limit. These are packaged-plugin and saved-design checks, not direct UI preview checks.

The Honeycomb entry accepts closed straight-line loops. Selected sketch outlines must be in the active sketch. The inset is approximated at rounded concave corners. The generator constrains trimmed endpoints to the boundary they touch, and computes clipped geometry and the inset outline at generation time. Changing cell size or gap does not regenerate the clipped geometry.

## Honeycomb face placement

When **Boundary geometry** contains exactly one face and no other selections, Honeycomb uses SolidCraft's public `model.faces`, `sketch.create` (`fixed: false`, `project_edges: true`), and `sketch.inspect` commands. This creates an `exact_face` native sketch attachment rather than a world-space approximation. The frame returned by `sketch.inspect` defines the sketch origin and local X/Y axes; the selected hit point only identifies which face was picked. The grid anchor (center or corner) is evaluated in that local frame, and the X/Y offsets and rotation are applied in sketch coordinates. Picked-point anchor is not supported on this face path. The attached sketch's local +Z agrees with the selected face's outward normal, so positive extrusion points away from the face and negative extrusion points back toward the body.

The verified face-placement subset is one exact planar face with one straight-edged outer boundary loop. The plugin rejects faces for which `model.faces` does not report an exact planar face, before it creates a sketch. Curved boundary edges, inner loops, multiple loops, and the selected sketch-point anchor are not supported by this face path. The ordinary XY boundary workflow remains unchanged. Native face attachment preserves host associativity for supported faces; the generated honeycomb curves themselves remain fixed sketch geometry, as in the original generator.

Packaged guest cases cover horizontal, vertical, tilted, transformed-root, and transformed-component faces. The generated sketches were reopened with `solidcraft-cli`, inspected, and then extruded in a separate direct-command measurement pass. Each contained the expected first complete cell center in local coordinates and the first edge angle matched the requested rotation plus the orientation's base angle. A 2 mm positive extrusion extended in the measured face-normal direction:

| Face case | Measured world normal | First complete cell center (local mm) | First edge angle | 2 mm positive extrusion |
| --- | --- | ---: | ---: | --- |
| Horizontal | (0, 0, 1) | (2, 3) | 143° (23° rotation) | Z: 10 → 12 mm |
| Vertical | (0, 1, 0) | (2, 6) | 150° (30° rotation) | Y: 40 → 42 mm |
| Tilted root body | (0.5, 0, 0.866) | (1, −15.321) | 103° (−17° rotation) | +X 1 mm, +Z 1.732 mm |
| Tilted transformed component | (0.5, 0, 0.866) | (2, 1) | 169° (19° rotation) | +X 1 mm, +Z 1.732 mm |

For the tilted root-body case, the host's local sketch frame places the projected outline center at local Y = −17.321 mm, so its center anchor plus the requested 2 mm Y offset yields −15.321 mm. The transformed-component case was checked with the occurrence path in the native face reference. The plugin-created feature kept the target body count unchanged; the separate extrusion measurement added one body and its timeline recomputed without errors. These measurements verify face attachment and coordinate mapping through the packaged guest; the extrusion used public commands after reopening the saved plugin result, not a special plugin extrusion path.

The desktop UI was disconnected during this run. Native host preview, interactive selection, and UI undo/redo were not manually exercised. Packaged `solidcraft-cli plugin test` runs the actual WASM guest but is not a desktop dialog test.

The revised first-release dialog schema uses host-native declaration ordering, collapsible sections, declarative conditional fields, viewport pickers, and choice icons. The implementation was based on the SolidCraft v0.51.2 public plugin-schema guide: https://github.com/tangency-labs/solidcraft/blob/v0.51.2/docs/plugins.md (field ordering, sections, visibility, selection annotations, and option icons). `plugin check` accepts the package schema but does not prove that every annotation renders as intended. Desktop interaction remains required to accept actual rendering, replace/clear picker behavior, Preview/Run/Cancel/one-Undo lifecycle, conditional rendering, and placement/alignment on XY, vertical, and tilted faces; none is claimed verified by packaged tests.

Supported first-release subset is narrower than the requested placement scope: Honeycomb supports boundary/face selection, a separate picked-point picker in XY mode, offsets and edge alignment; picked-point anchoring is explicitly unavailable on the face path. Perforate Plate currently has grouped field/profile selection and cell orientation only; it has no anchor, placement offsets, or edge alignment. These are recorded gaps, not permission to implement face-first cuts or later milestones. Component-occurrence edge alignment is explicitly rejected; root-level model edges only. The model-edge coordinate frame contract for attached sketches has not been demonstrated by desktop evidence and remains a placement verification blocker.

**Known conditional-field blocker:** `whole_cell_clearance` is hidden outside Whole-cell boundary mode, but the guest deliberately rejects a retained nonzero value for snap/free to preserve the existing scripted validation. No verified v0.51.2 reset-on-hide behavior is recorded, so changing away from Whole can leave the dialog with a hidden value that prevents Run. Until desktop verification establishes a safe reset behavior or a compatible dispatch distinction, this conditional control is not accepted as reliable. Do not silently discard nonzero clearance from legacy calls.

For the revised package, `solidcraft-cli` 0.51.2 reported no problems in `plugin check`; `plugin test --require-cases` passed 19/19 cases, including omitted-versus-empty anchor and boundary cases, plus tilted-face edge alignment with nonzero rotation/adjustment and existing XY/vertical/tilted face, Cell Grid, and regression fixtures. The omitted anchor case reaches the legacy active-sketch lookup; with no sketch open it fails there, while an explicit empty picker is rejected by the manifest's `minItems` validation. `cargo test --locked` passed 17 tests, including world-frame selection, tilted-frame projection, normal-to-plane rejection, curved-curve classification, and retained-clearance validation; the locked release WASM build, component conversion, and validation passed. The repository packaging script did not complete in this Windows Bash environment because `wasm-tools`, `zip`, and `cygpath` were not available on its Bash PATH. Its component/package checks were performed directly with `wasm-tools`, `Compress-Archive`, and the 0.51.2 CLI instead. This is packaged-guest evidence, not desktop dialog acceptance.

The saved horizontal `face-edge-alignment` result generated 59 complete cells and 130 clipped boundary edges. The tilted `face-tilted-edge-alignment` result generated 59 complete cells and 146 clipped boundary edges. I reopened the tilted result, ran `solidcraft-cli run target/inspect-tilted-alignment.json --in target/chief-fixes-final/face-tilted-edge-alignment.sc --results --json-out target/inspect-tilted-final.json --quiet`, then ran `python tests/assert-tilted-alignment.py target/inspect-tilted-final.json`. The check measured the first cell edge at −11° and its center at (0, −17.320508) mm in the attached sketch frame. This matches selected-edge direction −30° plus Pattern rotation 12° plus adjustment 7°. The saved-sketch assertion verifies geometry and frame plumbing, not the dialog picker or interactive lifecycle.

## References

- [SolidCraft 0.45.0 plugin guide](https://github.com/tangency-labs/solidcraft/blob/v0.45.0/docs/plugins.md)
- [SolidCraft command reference](https://docs.solidcraft.io/reference/commands.html)
- [SolidCraft plugin WIT](https://github.com/tangency-labs/solidcraft/blob/v0.45.0/crates/craft-plugin/wit/plugin.wit)
