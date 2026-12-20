# SolidCraft Honeycomb & Hexagon Generator

Generate editable honeycomb sketch lines or cut a native hexagonal perforation pattern into selected solid bodies.

![Honeycomb dialog and hexagon cells trimmed to a sketch outline in SolidCraft](docs/honeycomb-screenshot.png)

*Honeycomb settings and a generated pattern in a SolidCraft sketch.*

## Compatibility

The grouped, conditional native dialogs require SolidCraft Desktop v0.51.2 or newer. The plugin uses the `craft:plugin@0.1.0` guest interface and `commands@0.1` capability.

## Install

1. On GitHub, open **Releases** and download `solidcraft-honeycomb.zip`.
2. In SolidCraft Desktop, go to **Preferences → Plugins → Install plugin** and select the ZIP.
3. Review the requested command permissions and approve the package when SolidCraft prompts you.

For a development build, open a successful **Build SolidCraft plugin** run under **Actions**. Download the `solidcraft-honeycomb-plugin` artifact and extract `solidcraft-honeycomb.zip` from it.

## Quick start

1. Open a sketch, draw a closed outline with straight lines, and press **Esc** to exit the sketch tool.
2. For multiple regions, **Shift-click** the regions you want to fill, or select all boundary lines around each separate outline. The plugin detects a single closed outline automatically.
3. Open the plugin's **Honeycomb** entry in the **Model** ribbon, adjust settings, and select **Run**.

The plugin adds the pattern to your open sketch and keeps the original outline. Selected regions share one grid even when they are separated by a gap. You can undo the entire generation in one step. To extrude the pattern, finish the sketch and use SolidCraft's **Extrude** command.

### Place the honeycomb on a planar face

For the XY workflow, pick a sketch profile or boundary lines in **Boundary geometry** in the dialog. To place a pattern on a face, select one exact planar face in that picker and run **Honeycomb**. SolidCraft creates a native sketch attached to the selected face and projects its perimeter into that sketch. The generated cells and inset use the attached sketch's local XY coordinates, so grid offsets are along its local X and Y axes and rotation is in that plane. The face selection point identifies the face; it does not become the sketch origin. The origin and axes are the frame reported by SolidCraft's attached sketch. Legacy calls that omit `source_selection` retain the prior active-selection/auto-detection behavior; an explicitly empty picker is rejected.

The attached sketch's local +Z follows the selected face's outward normal. A later **Extrude** with positive direction goes out from the face; negative direction goes back toward the body. The attachment remains native and associative for supported model faces, including faces on transformed components. This face workflow currently accepts one exact planar face with one straight-edged outer loop. Curved edges, nonplanar faces, inner loops, multiple loops, and the selected sketch-point anchor are not supported in face mode. A nonplanar face is rejected before the sketch is created. The existing XY workflow remains available with its original boundary and anchor options.

Both dialogs group controls and provide orientation choices. Honeycomb has **Placement**, **Cell layout**, **Boundary**, and **Output** sections. Choose **Picked sketch point** under **Pattern anchor** to reveal its dedicated **Picked sketch point** picker; this is supported only in the XY sketch workflow, not on a face. Optional alignment accepts a straight sketch line or root-level model edge and adds its local-plane direction plus adjustment to Pattern rotation. Perforate Plate currently provides grouped field/profile placement and orientation, but does not provide Honeycomb-style offsets, point anchoring, or edge alignment. Flat-top and pointy-top orientations include diagrams. These are manifest labels; actual desktop rendering and interaction still require acceptance.

### Live preview

SolidCraft previews edit entries through its existing dialog: **Preview** is on by default, and the host reruns the same entry in a scratch design as inputs change. Turning Preview off waits for **Run**. Cancel discards the scratch edit; Run adopts a successful edit as one undo step. This plugin uses no file or storage commands, so it adds no saved plugin data. The Perforate Plate entry uses this same host preview for `solid.cell_grid`; there is no separate preview engine.

**Honeycomb** shows the outlines as thin bands in SolidCraft's preview colour. Open the dialog, choose **Boundary geometry**, and leave **Preview** checked. Changing the inputs redraws the pattern. **Run** adds editable sketch lines, and **Cancel** discards the preview bands.

## Perforate a plate

1. Make a solid plate and a sketch containing the closed profile for the perforation field. A nested closed loop inside a selected field profile is a keep-out.
2. Open **Perforate Plate** from the plugin's **Model** ribbon group. Pick one or more target bodies and one or more filled field profiles; all profiles must come from the same sketch. A nested loop stays a keep-out when you select its surrounding filled region. Do not pick the keep-out's interior region as another field.
3. Set the hexagon size, web thickness, rotation, boundary handling, and either a finite cut depth or **Through all**. Choose the cut direction relative to the sketch normal, then select **Run**.

The command creates one native **Cell Grid** cut feature. It cuts only the selected bodies and leaves other bodies alone. Size, web, rotation, and depth accept SolidCraft expressions (for example, `plate_width / 12` or `plate_thickness`). Complete geometry is rebuilt by the native feature when those expressions change.

Boundary handling follows SolidCraft's Cell Grid modes: **Whole cells inside field**, **Keep grid-aligned edge cells**, or **Trim cells to outline**. **Whole-cell clearance** is available only with whole-cell handling; it applies to every field and keep-out edge, so it is not a general plate-border setting. The clearance must be 0 mm in the other modes.

Cell Grid enforces its per-feature cell limit. If a layout exceeds the host's current limit, the plugin shows SolidCraft's reported cell count, limit, and suggestion; it does not hardcode the host limit, alter dimensions, or drop cells automatically. The Honeycomb sketch generator has a separate plugin-owned run budget, which is not the Cell Grid limit. Cell Grid cut faces do not have stable names, so avoid downstream features that depend on those face names. See [limitations and desktop verification](docs/LIMITATIONS.md) for recorded cases and remaining UI checks.

## Pattern settings

| Setting | What it does |
| --- | --- |
| **Hexagon size** | Distance across opposite flats, from 0.2 to 500 mm. |
| **Cell gap** | Distance between cells, from 0.05 mm to four times the hexagon size. |
| **Orientation** and **Pattern rotation** | Choose flat-top or pointy-top cells and rotate the hexagons and grid from −180° to 180° in the sketch plane. |
| **Pattern anchor** | Align the grid to a point, a corner, or the center. For **Selected sketch point**, choose the point in the dedicated picker shown after selecting that anchor mode. At zero offset, a corner anchor aligns a hexagon to both corresponding sides of the fill bounds when the shape allows it. |
| **Grid offset X** and **Grid offset Y** | Shift the grid right or up from the anchor in sketch coordinates, from 0 to 2,500 mm per axis. |
| **Trim cells at boundary** | Include clipped cells where the grid crosses the fill boundary. Turn it off to keep only complete hexagons. |
| **Inset width** | Use 0 mm to fill to the original boundary. Use at least 0.01 mm to create an inset outline and fill within it. Corner anchors then use the inset bounds. |

Use up to 250 cells per run. Cell gap must be at least 0.05 mm and no more than four times the selected hexagon size. The plugin accepts closed straight-edged boundaries, including concave outlines, from one sketch. See [limitations and desktop verification](docs/LIMITATIONS.md) for more detail.

## Edit an existing pattern

Open **Solid → Modify → Change Parameters** and edit the size and gap for the pattern you want to change, for example `honeycomb_2_size` and `honeycomb_2_gap`.

Complete cells resize and shift according to their original grid positions. Trimmed endpoints are constrained to the sketch boundary or to the inset outline when one is generated. Changes to cell size and gap do not recalculate the clipped edges or the cell count. To recalculate how the pattern fits the boundary, remove the previous pattern and generate it again.

## Build from source

The plugin uses SolidCraft's `craft:plugin@0.1.0` interface with the `commands@0.1` capability.

GitHub Actions runs the locked Rust tests, builds the WebAssembly module, checks the resulting component against the plugin WIT contract, and uploads the installable ZIP. A matching version tag, such as `v0.1.0`, also publishes the ZIP as a GitHub Release asset after those checks pass.

For a local build, install Rust stable with rustup and use Bash with `zip`, or Git Bash with Windows PowerShell. Run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown
cargo install wasm-tools --version 1.263.0 --locked
bash scripts/package.sh
```

The packaging script writes `dist/solidcraft-honeycomb.zip`. Use the GitHub Actions package when distributing builds. CI remaps local build paths and checks the packaged component for machine-specific paths.

## License

MIT. See [LICENSE](LICENSE).
