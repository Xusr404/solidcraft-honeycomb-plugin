# Implementation plan

## Scope and controls

This plan is a gated handoff. **R0 is complete.** The current authorization is
exactly **First release — Native dialogs and reliable placement** below;
subsequent milestones remain unauthorized. Complete one milestone at a time
and return to the chief before starting each subsequent milestone. Preserve
existing behavior, public input names, scripts, and saved calls. Do not modify
SolidCraft, copy or translate GPL source, publish, or commit.

The first-release request is a native, organized dialog for **both Honeycomb
and Perforate Plate**, plus dependable placement. Later native editing and
expanded cut behavior are gated below; they are not part of R0 or first release.

## R0 — Documentation/configuration handoff (complete)

- Record the requested first-release behavior, the later gated work, required
  verification, and evidence/unknown distinctions in this plan.
- Treat existing repository documentation and recorded verification as the
  evidence baseline. Do not repeat host research or infer undocumented host
  capabilities.
- Make no feature, geometry, or source changes. Do not rewrite existing dirty
  files; preserve all pre-existing tracked modifications and untracked files.
- Stop after this handoff and request chief review before any implementation.

## First release — Native dialogs and reliable placement (authorized; desktop acceptance pending)

After chief approval, implement only this milestone for both commands.
Preserve existing behavior, input names and defaults, scripts, and saved calls.
Do not expand face support beyond evidence of host capabilities.

Both dialogs use native **Placement**, **Cell layout**, **Boundary**, and
**Output** sections, in that order, with native dividers and collapsible
sections. Geometry selection comes first, before dependent controls, so the
workflow supports geometry-first invocation as well as preselection. Keep
visible boundary references separate from conditional anchor-point pickers.

User control mapping:

- **Placement:** geometry/profile or planar face; boundary; anchor; alignment
  edge; local-plane X/Y offsets. Honeycomb boundaries are sketch profiles,
  closed chains, or planar faces only within the already verified host support.
  Provide center and corner anchors, and a picked sketch point that positions
  the center of one cell. Edge alignment accepts a straight sketch line or
  model edge, projects its direction into the local plane, and offers an
  adjustment rotation. Reject degenerate or invalid references with an inline
  error beside the picker.
- **Cell layout:** size, gap/web, orientation, and rotation.
- **Boundary:** supported whole/trim/snap behavior, inset/clearance, and
  keep-outs. Show only applicable controls: finite depth only when finite depth
  is selected; clearance only for Whole-cell handling; point picker only for
  Picked-point anchoring.
- **Output:** target(s), direction, and, for Perforate Plate, through-all or
  finite depth.
- Include orientation diagrams and clearly distinguish the host-reported Cell
  Grid feature limit from any plugin-owned sketch-generation cap. Never present
  a plugin cap as the host limit or hardcode host guidance.

Required desktop verification before calling the milestone complete:

- For both commands, exercise viewport selection lifecycle, including setting,
  replacing, and clearing picks; geometry-first invocation; and preselection.
- Verify Preview, Run, Cancel, and exactly one Undo behavior.
- Verify legacy scripts and saved-call regression with unchanged input names
  and defaults.
- Verify placement position and angle on XY, vertical, and tilted faces;
  invalid-reference feedback; conditional controls; diagrams; and limit
  guidance.

Current implementation is a partial subset, not milestone completion:
Honeycomb picked-point anchoring is XY-only; Perforate Plate currently has no
anchor, offsets, or edge alignment; component-occurrence alignment is rejected.
The hidden Whole-cell clearance may retain a nonzero value after switching
modes and prevent Run. Desktop verification and a compatible fix or a chief
approved scope decision are required. Do not expand into later face-first cuts
to fill these gaps.

The desktop UI and interactive lifecycle checks above remain required for
acceptance. Packaged guest checks below do not satisfy them; this milestone is
not complete until the desktop evidence is obtained and independently reviewed.

## Later gated milestones (each requires separate chief authorization)

### Face-first native cut and verified projection behavior

Implement a face-first native cut with the owning body as the default target
and an attached projected sketch committed in the same undo step. Retain the
existing sketch-profile path, including partial fields and custom keep-outs.
Verify projection and loop behavior before relying on them. Curved perimeters
and automatic keep-outs derived from existing holes are out of scope until
projection support for those cases is verified.

Measure dense preview and Cancel performance before enabling face-first
defaulting or expanding scope. A user-reported run of 413 holes took
approximately 21 seconds; this is not a reproduced benchmark.

### Native rim/raised cells

Only after placement reliability has been demonstrated, evaluate native rim
and raised-cell output. Keep this separate from the face-first cut milestone
unless the chief explicitly approves otherwise.

### Persisted native Cell Grid editing

Support native Cell Grid **Edit Pattern** only if settings and the native
timeline-feature reference persist with the design. Reopening must prefill the
existing settings, and Apply must update the existing feature rather than
create a duplicate. Verify save/reopen, independent edits to multiple
patterns, and Undo/Redo in the host. Generated-line editing is deferred because
generated lines may have dependent features.

## Evidence baseline and open verification

`README.md` and `docs/LIMITATIONS.md` record existing packaged-plugin checks,
saved-design measurements, and face-placement measurements. The recorded
face-placement subset includes planar faces with one straight-edged outer
loop; the measurements cover horizontal, vertical, tilted root, and tilted
transformed-component cases. These are packaged guest/direct-command checks,
not manual desktop dialog or viewport interaction tests.

The recorded limitations explicitly say the desktop app was disconnected for
the prior verification: visual dialog behavior, interactive selection,
preview changes, Cancel, and desktop undo/redo were not manually exercised.
Do not describe those as verified. Current host support for the future native
cut, expanded loop projection, dense-preview performance, native rim/raised
cells, and persisted Edit Pattern scenarios remains to be established in their
respective approved milestones. Existing face-placement measurements do not
establish dialog selection capabilities or broader boundary support.

## Handoff rule

At each milestone boundary, report changed paths, checks actually performed,
known limitations, and blockers/questions to the chief, then stop. Do not
continue into a later milestone without explicit authorization.
