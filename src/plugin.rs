use super::{
    geometry::{self, polygon_area, Orientation, Point},
    parameter_names::{ParameterList, ParameterNames},
};
use craft::plugin::{
    commands, control, log,
    types::{FieldFailure, PluginError},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use wit_bindgen::generate;

generate!({ path: "wit", world: "command-plugin" });

const HOST_CALL_LIMIT: usize = 256;
// Preview detection, one selection read, one sketch inspection, and three parameter calls.
const SETUP_CALLS: usize = 6;
const MAX_THIN_EXTRUDE_CURVES: usize = 1000;
// Covers the largest supported cell pitch (500 mm size plus 2000 mm gap).
const MAX_GRID_OFFSET_MM: f64 = 2_500.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parameters {
    #[serde(default)]
    source_selection: Option<Vec<Value>>,
    #[serde(default)]
    anchor_selection: Option<Vec<Value>>,
    #[serde(default)]
    alignment_edge: Vec<Value>,
    #[serde(default)]
    alignment_mode: AlignmentMode,
    #[serde(default)]
    alignment_adjustment_deg: f64,
    #[serde(default = "default_output_mode")]
    output_mode: String,
    #[serde(default)]
    orientation: Orientation,
    #[serde(default = "default_size")]
    across_flats_mm: f64,
    #[serde(default = "default_gap")]
    gap_mm: f64,
    #[serde(default)]
    rotation_deg: f64,
    #[serde(
        default = "default_include_partial_cells",
        alias = "trim_cells_at_boundary"
    )]
    include_partial_cells: bool,
    #[serde(default)]
    anchor_mode: AnchorMode,
    #[serde(default)]
    offset_x_mm: f64,
    #[serde(default)]
    offset_y_mm: f64,
    #[serde(default)]
    outline_inset_mm: Option<f64>,
    // Keep accepting the separate checkbox and width from older scripts.
    #[serde(default)]
    boundary_inset: bool,
    #[serde(default = "default_boundary_inset")]
    boundary_inset_mm: f64,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
enum AlignmentMode {
    #[default]
    #[serde(rename = "None")]
    None,
    #[serde(rename = "Edge")]
    Edge,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
enum AnchorMode {
    #[default]
    #[serde(rename = "Center", alias = "center")]
    Center,
    #[serde(rename = "Selected sketch point", alias = "selected_point")]
    SelectedPoint,
    #[serde(rename = "Bottom left", alias = "bbox_bottom_left")]
    BottomLeft,
    #[serde(rename = "Bottom right", alias = "bbox_bottom_right")]
    BottomRight,
    #[serde(rename = "Top left", alias = "bbox_top_left")]
    TopLeft,
    #[serde(rename = "Top right", alias = "bbox_top_right")]
    TopRight,
}

fn default_size() -> f64 {
    10.0
}
fn default_gap() -> f64 {
    0.5
}
fn default_include_partial_cells() -> bool {
    true
}
fn default_boundary_inset() -> f64 {
    2.0
}
fn default_output_mode() -> String {
    "Editable sketch lines".into()
}

impl Parameters {
    fn validate(&self) -> Result<(), (String, String)> {
        let fail = |field: &str, reason: &str| (field.to_owned(), reason.to_owned());
        if !self.across_flats_mm.is_finite() || !(0.2..=500.0).contains(&self.across_flats_mm) {
            return Err(fail(
                "across_flats_mm",
                "Hexagon size must be between 0.2 and 500 mm.",
            ));
        }
        if !self.gap_mm.is_finite()
            || self.gap_mm < 0.05
            || self.gap_mm > self.across_flats_mm * 4.0
        {
            return Err(fail(
                "gap_mm",
                &format!(
                    "Cell gap must be at least 0.05 mm and no more than four times the selected hexagon size ({} mm).",
                    self.across_flats_mm
                ),
            ));
        }
        if !(-180.0..=180.0).contains(&self.rotation_deg) {
            return Err(fail(
                "rotation_deg",
                "Pattern rotation must be between -180° and 180°.",
            ));
        }
        if !(-180.0..=180.0).contains(&self.alignment_adjustment_deg) {
            return Err(fail(
                "alignment_adjustment_deg",
                "Alignment adjustment must be between −180° and 180°.",
            ));
        }
        if self.output_mode != "Editable sketch lines" {
            return Err(fail("output_mode", "Choose Editable sketch lines."));
        }
        if !(0.0..=MAX_GRID_OFFSET_MM).contains(&self.offset_x_mm) {
            return Err(fail(
                "offset_x_mm",
                "Grid offset X must be between 0 and 2500 mm.",
            ));
        }
        if !(0.0..=MAX_GRID_OFFSET_MM).contains(&self.offset_y_mm) {
            return Err(fail(
                "offset_y_mm",
                "Grid offset Y must be between 0 and 2500 mm.",
            ));
        }
        if let Some(width) = self.outline_inset_mm {
            if width != 0.0 && !(0.01..=1_000_000.0).contains(&width) {
                return Err(fail(
                    "outline_inset_mm",
                    "Inset width must be 0 mm or between 0.01 and 1,000,000 mm.",
                ));
            }
        } else if !(0.01..=1_000_000.0).contains(&self.boundary_inset_mm) {
            return Err(fail(
                "boundary_inset_mm",
                "Inset width must be between 0.01 and 1,000,000 mm.",
            ));
        }
        Ok(())
    }

    fn inset_width(&self) -> f64 {
        self.outline_inset_mm.unwrap_or(if self.boundary_inset {
            self.boundary_inset_mm
        } else {
            0.0
        })
    }
}

struct Boundary {
    sketch_id: Option<u64>,
    sketch_name: String,
    polygons: Vec<Vec<Point>>,
    selected_anchor: Option<Point>,
    alignment_plane: Option<Value>,
}

struct Segment {
    id: String,
    a: Point,
    b: Point,
}

struct BoundaryLoop {
    polygon: Vec<Point>,
    curve_ids: HashSet<String>,
}

struct HoneycombPlugin;

impl exports::craft::plugin::entry::Guest for HoneycombPlugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        if entry == "perforate-plate" {
            return execute_perforate_plate(&params);
        }
        if entry != "generate" {
            return Err(PluginError::InvalidInput(FieldFailure {
                field: "entry".into(),
                reason: format!(
                    "Unknown entry '{entry}'. Expected 'generate' or 'perforate-plate'."
                ),
            }));
        }
        let args: Parameters = serde_json::from_str(&params).map_err(|e| {
            PluginError::InvalidInput(FieldFailure {
                field: "params".into(),
                reason: format!("Invalid generator parameters: {e}"),
            })
        })?;
        args.validate()
            .map_err(|(field, reason)| PluginError::InvalidInput(FieldFailure { field, reason }))?;
        if args.anchor_mode == AnchorMode::SelectedPoint
            && args.anchor_selection.as_ref().is_some_and(Vec::is_empty)
        {
            return Err(field_error(
                "anchor_selection",
                "The picked-point field was explicitly cleared. Pick one sketch point or omit the field for legacy selection fallback.",
            ));
        }

        let selection_items = if let Some(selection) = &args.source_selection {
            if selection.is_empty() {
                return Err(field_error(
                    "source_selection",
                    "Select boundary geometry, or omit this field to use the legacy active-selection workflow.",
                ));
            }
            selection.clone()
        } else {
            let selected = run("selection.get", json!({"detail":true}))?;
            selected["items"].as_array().cloned().unwrap_or_default()
        };
        let placement_faces: Vec<_> = selection_items
            .iter()
            .filter(|item| selection_kind(item) == "face")
            .collect();
        let (boundary, face_placement) = if placement_faces.is_empty() {
            (
                read_boundary(
                    args.anchor_mode,
                    &selection_items,
                    args.anchor_selection.as_deref(),
                )?,
                None,
            )
        } else {
            if placement_faces.len() != 1 || selection_items.len() != 1 {
                return Err(selection_error(
                    "Select one planar face by itself for face placement, or clear the face and select sketch boundary geometry for the XY workflow.",
                ));
            }
            if args.anchor_mode == AnchorMode::SelectedPoint {
                return Err(selection_error(
                    "Selected sketch point anchoring is available in the XY workflow. Face placement uses the face-local boundary and its fill anchor.",
                ));
            }
            let (sketch_id, frame, face_name) = create_face_sketch(placement_faces[0])?;
            (
                read_face_boundary(sketch_id)?,
                Some(json!({
                    "face": face_name,
                    "sketch_id": sketch_id,
                    "frame": frame,
                    "origin": "The sketch origin and X/Y axes are the local frame returned by SolidCraft for the attached face; the face pick point identifies the face and is not treated as the sketch origin.",
                    "extrusion": "The sketch-local +Z axis follows the selected face normal; positive Extrude goes away from the face and negative Extrude goes into the part."
                })),
            )
        };
        let rotation_deg = if args.alignment_mode == AlignmentMode::Edge {
            if args.alignment_edge.len() != 1 {
                return Err(field_error(
                    "alignment_edge",
                    "Select exactly one straight sketch line or model edge for alignment.",
                ));
            }
            let plane = boundary.alignment_plane.as_ref().ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "Could not determine a world frame for this sketch. Model-edge alignment is unavailable here.",
                )
            })?;
            edge_aligned_rotation(
                &args.alignment_edge[0],
                plane,
                args.orientation,
                args.rotation_deg,
                args.alignment_adjustment_deg,
                boundary.sketch_id,
            )?
        } else {
            args.rotation_deg
        };
        let inset = args.inset_width();
        let use_inset = inset > 0.0;
        let outlines = if use_inset {
            let outlines =
                geometry::inset_outlines(&boundary.polygons, inset).map_err(selection_error)?;
            if outlines.is_empty() {
                return Err(selection_error(
                    "No inset outline fits. Reduce the inset width.",
                ));
            }
            outlines
        } else {
            Vec::new()
        };
        let fill_area = if use_inset {
            &outlines
        } else {
            &boundary.polygons
        };
        let anchor = anchor_point(fill_area, boundary.selected_anchor, &args, rotation_deg)?;
        let pattern = geometry::pattern_in_boundary(
            fill_area,
            anchor,
            args.orientation,
            args.across_flats_mm,
            args.gap_mm,
            rotation_deg,
            args.include_partial_cells,
            use_inset,
        ).map_err(|limit| match limit {
            geometry::PatternLimit::CellCount => selection_error(&format!(
                "The plugin-owned sketch generator supports at most {} cells per run; this is separate from SolidCraft's Cell Grid limit. Increase hexagon size or generate smaller regions separately.",
                geometry::MAX_CELLS
            )),
            geometry::PatternLimit::SearchArea => selection_error(
                "The selected area spans too many grid positions to search in one run. Increase the hexagon size or generate smaller regions separately."
            ),
        })?;
        if pattern.complete_cells.is_empty() && pattern.clipped_paths.is_empty() {
            return Err(PluginError::InvalidInput(FieldFailure {
                field: "selection".into(),
                reason: if use_inset {
                    "No honeycomb fits inside the inset at this grid position. Reduce the inset width or hexagon size, or adjust the grid offsets.".into()
                } else if args.include_partial_cells {
                    "No hexagon edges intersect the selected outline. Increase the outline size or reduce the hexagon size.".into()
                } else {
                    "No complete hexagon fits at this grid position. Adjust the X/Y grid offsets, reduce the hexagon size, or enable Trim cells at boundary.".into()
                },
            }));
        }
        let drawing_calls =
            outlines.len() + pattern.complete_cells.len() + pattern.clipped_paths.len();
        // Face placement adds model.faces, sketch.create, and a frame inspection.
        // Edge alignment can inspect the selected sketch or model edge.
        let face_calls = if face_placement.is_some() { 3 } else { 0 };
        let alignment_calls = usize::from(args.alignment_mode == AlignmentMode::Edge);
        let tie_calls = usize::from(!pattern.clipped_paths.is_empty());
        let max_drawing_calls =
            HOST_CALL_LIMIT - SETUP_CALLS - face_calls - alignment_calls - tie_calls;
        if drawing_calls > max_drawing_calls {
            return Err(selection_error(&format!(
                "This pattern needs {drawing_calls} sketch paths, but this plugin's sketch-generation call budget is {max_drawing_calls} paths per run. This is separate from SolidCraft's Cell Grid limit. Increase the hexagon size or divide the area into smaller runs. Turning off Trim cells at boundary can also reduce the path count."
            )));
        }
        let spare_calls = max_drawing_calls - drawing_calls;
        let clipped_edge_count = pattern
            .clipped_paths
            .iter()
            .map(|path| path.len() - 1)
            .sum::<usize>();

        if run("plugin.preview", json!({}))?["preview"] == true {
            let inset_curves = outlines.iter().map(Vec::len).sum::<usize>();
            let cell_curves = 6 * pattern.complete_cells.len() + clipped_edge_count;
            let extrusion_calls = inset_curves.div_ceil(MAX_THIN_EXTRUDE_CURVES)
                + cell_curves.div_ceil(MAX_THIN_EXTRUDE_CURVES);
            // Preview replaces the three parameter calls and loose-end tying with extrusions.
            if extrusion_calls > spare_calls + 3 + tie_calls {
                return Err(selection_error("Too many sketch curves to preview. Increase the hexagon size or preview a smaller region."));
            }
            return draw_pattern_preview(&boundary, &outlines, &pattern, anchor, &args);
        }

        // Commands run in one scratch transaction. XY mode keeps the user's
        // sketch open; face mode creates a native sketch attached to the face.
        let existing: ParameterList =
            serde_json::from_value(run("parameters.list", json!({"filter":"all"}))?)
                .map_err(|e| PluginError::Trap(format!("Invalid parameters.list response: {e}")))?;
        let names = ParameterNames::allocate(&existing);
        let group = format!("Honeycomb {}", names.index);
        add_parameter(
            &names.size,
            args.across_flats_mm,
            &format!(
                "Hexagon size across flats for {group} in sketch {:?}.",
                boundary.sketch_name
            ),
        )?;
        add_parameter(
            &names.gap,
            args.gap_mm,
            &format!(
                "Edge-to-edge cell gap for {group} in sketch {:?}.",
                boundary.sketch_name
            ),
        )?;

        if spare_calls >= 3 {
            control::progress(0.15, "Adding honeycomb to the open sketch");
        }
        for outline in &outlines {
            check_cancelled()?;
            let points: Vec<_> = outline.iter().copied().map(fixed_point).collect();
            run(
                "sketch.line",
                json!({"points": points, "closed": true, "infer": false, "connect": false}),
            )?;
        }

        for cell in &pattern.complete_cells {
            check_cancelled()?;
            let points = cell.vertices.map(|point| {
                [
                    expression(
                        anchor.x,
                        point.x_pitch,
                        point.x_size,
                        &names.size,
                        &names.gap,
                    ),
                    expression(
                        anchor.y,
                        point.y_pitch,
                        point.y_size,
                        &names.size,
                        &names.gap,
                    ),
                ]
            });
            run(
                "sketch.line",
                json!({
                    "points":points, "closed":true, "infer":false, "connect":false
                }),
            )?;
        }
        let mut clipped_endpoints = Vec::with_capacity(pattern.clipped_paths.len() * 2);
        for path in &pattern.clipped_paths {
            check_cancelled()?;
            let points: Vec<_> = path.iter().copied().map(fixed_point).collect();
            let line = run(
                "sketch.line",
                json!({
                    "points":points,
                    "closed":false, "infer":false, "connect":false
                }),
            )?;
            let endpoints = line["created"]["points"]
                .as_array()
                .filter(|points| points.len() == path.len())
                .ok_or_else(|| {
                    PluginError::Trap("sketch.line did not return the trimmed path's points".into())
                })?;
            clipped_endpoints.push(endpoints[0].clone());
            clipped_endpoints.push(endpoints[endpoints.len() - 1].clone());
        }
        let boundary_constraints = if clipped_endpoints.is_empty() {
            0
        } else {
            // Pass only new path endpoints so existing loose ends are left alone.
            let tied = run("sketch.loose_ends.tie", json!({"points":clipped_endpoints}))?;
            tied["constraints"]
                .as_array()
                .ok_or_else(|| PluginError::Trap("Tie Loose Ends did not return constraints".into()))?
                .len()
        };
        check_cancelled()?;

        let editable = json!({"across_flats_mm":names.size, "gap_mm":names.gap});
        if spare_calls >= 1 {
            log::log(log::Level::Info, &format!(
            "Added {} complete hexagons and {} clipped boundary edges to open sketch {:?} (ID {:?}). Editable parameters: {}",
                pattern.complete_cells.len(), clipped_edge_count, boundary.sketch_name, boundary.sketch_id, editable
            ));
        }
        if spare_calls >= 2 {
            control::progress(1.0, "Added honeycomb to the open sketch");
        }
        Ok(json!({
            "status":"created",
            "cells":pattern.complete_cells.len(),
            "clipped_edges":clipped_edge_count,
            "boundary_constraints":boundary_constraints,
            "sketch":boundary.sketch_name,
            "sketch_id":boundary.sketch_id,
            "boundary_curves":boundary.polygons.iter().map(Vec::len).sum::<usize>(),
            "regions":boundary.polygons.len(),
            "boundary_inset_mm":inset,
            "inset_outlines":outlines.len(),
            "parameters":editable,
            "face_placement":face_placement,
            "note":if clipped_edge_count == 0 { "The selected boundary remains in the open sketch. Edit size and gap in Solid > Modify > Change Parameters." } else { "Cut-off boundary edges are positioned for the size and gap used during generation; rerun the generator after changing those parameters." }
        }).to_string())
    }
}

fn draw_pattern_preview(
    boundary: &Boundary,
    outlines: &[Vec<Point>],
    pattern: &geometry::BoundaryPattern,
    anchor: Point,
    args: &Parameters,
) -> Result<String, PluginError> {
    let sketch = boundary
        .sketch_id
        .ok_or_else(|| PluginError::Trap("The preview sketch has no ID".into()))?;
    let thickness = (args.gap_mm * 0.45).min(args.across_flats_mm * 0.06).min(0.35);
    let size = args.across_flats_mm;
    let pitch = size + args.gap_mm;
    let (min_x, min_y, max_x, max_y) = boundary.polygons.iter().flatten().fold(
        (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        |(min_x, min_y, max_x, max_y), point| {
            (min_x.min(point.x), min_y.min(point.y), max_x.max(point.x), max_y.max(point.y))
        },
    );
    // SolidCraft lifts the selected profile fill toward the camera. Lift the
    // preview bands clear of that fill while keeping each band shallow.
    let lift = ((max_x - min_x).min(max_y - min_y) * 0.012).clamp(0.01, 5.0);

    // Stock SolidCraft draws body changes in plugin previews. Keep the thin bands
    // in the host's scratch design and use the same paths as the committed sketch.
    let mut inset_curves = Vec::new();
    for outline in outlines {
        draw_preview_path(sketch, outline, true, &mut inset_curves)?;
    }
    extrude_preview_curves(sketch, &inset_curves, thickness, lift)?;

    let mut cell_curves = Vec::new();
    for cell in &pattern.complete_cells {
        let points = cell.vertices.map(|vertex| vertex.position(anchor, size, pitch));
        draw_preview_path(sketch, &points, true, &mut cell_curves)?;
    }
    for path in &pattern.clipped_paths {
        draw_preview_path(sketch, path, false, &mut cell_curves)?;
    }
    extrude_preview_curves(sketch, &cell_curves, thickness, lift)?;

    Ok(json!({
        "status": "preview",
        "cells": pattern.complete_cells.len(),
        "clipped_edges": cell_curves.len() - 6 * pattern.complete_cells.len(),
        "inset_outlines": outlines.len(),
    }).to_string())
}

fn draw_preview_path(
    sketch: u64,
    path: &[Point],
    closed: bool,
    curves: &mut Vec<String>,
) -> Result<(), PluginError> {
    check_cancelled()?;
    let points: Vec<_> = path.iter().map(|point| [point.x, point.y]).collect();
    let drawn = run(
        "sketch.line",
        json!({"sketch": sketch, "points": points, "closed": closed, "infer": false, "connect": false}),
    )?;
    let ids = serde_json::from_value::<Vec<String>>(drawn["created"]["curves"].clone())
        .map_err(|error| PluginError::Trap(format!("Invalid preview curve IDs from sketch.line: {error}")))?;
    curves.extend(ids);
    Ok(())
}

fn extrude_preview_curves(
    sketch: u64,
    curves: &[String],
    thickness: f64,
    lift: f64,
) -> Result<(), PluginError> {
    for batch in curves.chunks(MAX_THIN_EXTRUDE_CURVES) {
        check_cancelled()?;
        run(
            "solid.extrude",
            json!({
                "sketch": sketch, "curves": batch, "thin": true, "thickness": thickness,
                "start_offset": lift, "distance": thickness.min(0.05),
                "operation": "new", "name": "Honeycomb preview",
            }),
        )?;
    }
    Ok(())
}

fn fixed_point(point: Point) -> [String; 2] {
    [format!("{:.15} mm", point.x), format!("{:.15} mm", point.y)]
}

fn expression(origin: f64, pitch_factor: f64, size_factor: f64, size: &str, gap: &str) -> String {
    format!("{origin:.15} mm {pitch_factor:+.15} * ({size} + {gap}) {size_factor:+.15} * {size}")
}

fn execute_perforate_plate(params: &str) -> Result<String, PluginError> {
    let args = crate::perforation::parse(params).map_err(|error| {
        PluginError::InvalidInput(FieldFailure {
            field: "params".into(),
            reason: format!("Invalid Perforate Plate settings: {error}"),
        })
    })?;
    let command_params = args
        .command_params()
        .map_err(|(field, reason)| PluginError::InvalidInput(FieldFailure { field, reason }))?;
    let output = run("solid.cell_grid", command_params).map_err(|error| match error {
        PluginError::CommandFailed(command_failure) => {
            let (field, reason) = crate::perforation::command_failure(&command_failure.reason);
            PluginError::InvalidInput(FieldFailure { field, reason })
        }
        error => error,
    })?;
    Ok(output.to_string())
}

fn read_boundary(
    anchor_mode: AnchorMode,
    items: &[Value],
    anchor_items: Option<&[Value]>,
) -> Result<Boundary, PluginError> {
    let mut sketch_id = None;
    let mut curve_ids = Vec::new();
    let mut profile_indices = Vec::new();
    let mut selected_point_refs = Vec::new();
    for item in items {
        let kind = selection_kind(item);
        let entity_kind = item["entity"]["kind"]
            .as_str()
            .or_else(|| item["entity"]["type"].as_str())
            .unwrap_or("");
        if kind.contains("point") || entity_kind.contains("point") {
            let id = item["id"]
                .as_str()
                .or_else(|| item["point"].as_str())
                .or_else(|| item["entity"]["id"].as_str())
                .map(str::to_owned);
            let point = [
                &item["position"],
                &item["at"],
                &item["point"],
                &item["coordinates"],
                &item["entity"]["position"],
                &item["entity"]["point"],
            ]
            .into_iter()
            .find(|value| coordinate(value).is_some());
            selected_point_refs.push((id, point));
            if let Some(id_value) = item["sketch"]
                .as_u64()
                .or_else(|| item["sketch"]["id"].as_u64())
            {
                if sketch_id.is_some_and(|old| old != id_value) {
                    return Err(field_error(
                        "source_selection",
                        "Select an anchor point from the same sketch as the boundary.",
                    ));
                }
                sketch_id = Some(id_value);
            }
            continue;
        }
        if kind == "profile" {
            let this_sketch = item["sketch"]
                .as_u64()
                .or_else(|| item["sketch"]["id"].as_u64());
            if let Some(id_value) = this_sketch {
                if sketch_id.is_some_and(|old| old != id_value) {
                    return Err(field_error(
                        "source_selection",
                        "Select a profile from the active sketch only.",
                    ));
                }
                sketch_id = Some(id_value);
                let index = item["index"].as_u64().ok_or_else(|| {
                    field_error(
                        "source_selection",
                        "Could not read the selected sketch profile.",
                    )
                })?;
                if !profile_indices.contains(&index) {
                    profile_indices.push(index);
                }
            }
            continue;
        }
        if kind != "sketch_curve" && kind != "external_sketch_curve" {
            continue;
        }
        let Some(id) = item["id"].as_str() else {
            continue;
        };
        let this_sketch = item["sketch"]
            .as_u64()
            .or_else(|| item["sketch"]["id"].as_u64());
        if let Some(id_value) = this_sketch {
            if sketch_id.is_some_and(|old| old != id_value) {
                return Err(field_error(
                    "source_selection",
                    "Select boundary lines from one sketch only.",
                ));
            }
            sketch_id = Some(id_value);
            curve_ids.push(id.to_owned());
        }
    }
    let sketch = run("sketch.inspect", json!({})).map_err(|error| match error {
        PluginError::CommandFailed(_) => field_error(
            "source_selection",
            "Open a sketch before running the honeycomb generator.",
        ),
        error => error,
    })?;
    let active_sketch_id = sketch["id"]
        .as_u64()
        .or_else(|| sketch["sketch_id"].as_u64())
        .or_else(|| sketch["sketch"]["id"].as_u64());
    if sketch_id.is_some() && sketch_id != active_sketch_id {
        return Err(field_error(
            "source_selection",
            "Select profiles, boundary lines, and anchor points from the active sketch only.",
        ));
    }
    let sketch_name = sketch["name"]
        .as_str()
        .or_else(|| sketch["sketch_name"].as_str())
        .unwrap_or("Active Sketch")
        .to_owned();
    let points = point_positions(&sketch);
    let selected_anchor = if anchor_mode == AnchorMode::SelectedPoint {
        let refs = if anchor_items.is_none() {
            &selected_point_refs
        } else {
            selected_point_refs.clear();
            for item in anchor_items.unwrap_or_default() {
                let picked_sketch = item["sketch"]
                    .as_u64()
                    .or_else(|| item["sketch"]["id"].as_u64());
                if picked_sketch.is_some() && picked_sketch != active_sketch_id {
                    return Err(field_error(
                        "anchor_selection",
                        "Pick the anchor point from the same active sketch as the boundary.",
                    ));
                }
                let point = [
                    &item["position"],
                    &item["at"],
                    &item["point"],
                    &item["coordinates"],
                    &item["entity"]["position"],
                ]
                .into_iter()
                .find(|value| coordinate(value).is_some());
                selected_point_refs.push((item["id"].as_str().map(str::to_owned), point));
            }
            &selected_point_refs
        };
        if refs.len() != 1 {
            return Err(field_error(
                "anchor_selection",
                "Select exactly one sketch point to use as the pattern anchor.",
            ));
        }
        let (id, direct) = &refs[0];
        id.as_ref().and_then(|id| points.get(id).copied())
            .or_else(|| direct.and_then(|position| sketch_position(position, &sketch["plane"])))
            .ok_or_else(|| field_error("anchor_selection", "Could not read the selected sketch point. Select a sketch point, not a line or profile."))
            .map(Some)?
    } else {
        None
    };
    let curves = sketch["curves"]
        .as_array()
        .ok_or_else(|| PluginError::Trap("sketch.inspect did not return sketch curves".into()))?;
    let all_segments = collect_segments(curves, &points, None)?;
    let loops = closed_line_loops(all_segments);
    let mut polygons = Vec::new();
    if !profile_indices.is_empty() {
        let profiles = sketch["profiles"].as_array().ok_or_else(|| {
            PluginError::Trap("sketch.inspect did not return sketch profiles".into())
        })?;
        for index in profile_indices {
            let profile = profiles.iter().find(|profile| profile["index"].as_u64() == Some(index))
                .or_else(|| profiles.get(index as usize)).ok_or_else(|| {
                    selection_error("A selected sketch profile was not found; reselect the regions and try again.")
                })?;
            let polygon = profile_polygon(profile, curves, &points, &loops)?;
            if !polygons.contains(&polygon) {
                polygons.push(polygon);
            }
        }
    }
    if !curve_ids.is_empty() {
        let selected: HashSet<&str> = curve_ids.iter().map(String::as_str).collect();
        let segments = collect_segments(curves, &points, Some(&selected))?;
        if segments.len() != selected.len() {
            return Err(selection_error("Some selected boundary lines could not be read. Select all straight lines around each outline."));
        }
        let selected_loops = closed_line_loops(segments);
        if selected_loops
            .iter()
            .map(|outline| outline.curve_ids.len())
            .sum::<usize>()
            != selected.len()
        {
            return Err(selection_error(
                "Selected lines must form one or more complete closed outlines.",
            ));
        }
        for outline in selected_loops {
            polygons.push(outline.polygon);
        }
    }

    if polygons.is_empty() {
        if loops.len() == 1 {
            polygons.push(loops.into_iter().next().unwrap().polygon);
        } else if loops.len() > 1 {
            return Err(selection_error("Close Honeycomb and end any active sketch tool with Esc. Shift-click the regions to fill (or select all their boundary lines), then reopen Honeycomb."));
        }
    }
    if polygons.is_empty() {
        return Err(selection_error(
            "Could not find a closed straight-line outline in the active sketch.",
        ));
    }
    Ok(Boundary {
        sketch_id: active_sketch_id,
        sketch_name,
        polygons,
        selected_anchor,
        alignment_plane: alignment_plane(&sketch, true),
    })
}

fn profile_polygon(
    profile: &Value,
    curves: &[Value],
    points: &HashMap<String, Point>,
    loops: &[BoundaryLoop],
) -> Result<Vec<Point>, PluginError> {
    let unmapped = || {
        selection_error("Could not read the selected profile as a closed straight-line outline. Try selecting its boundary lines.")
    };
    if profile["holes"]
        .as_array()
        .is_some_and(|holes| !holes.is_empty())
    {
        return Err(selection_error("Select a profile without holes."));
    }

    let area = ["area_mm2", "area", "profile_area_mm2"]
        .iter()
        .find_map(|key| profile[*key].as_f64())
        .map(f64::abs);
    let area_matches = |polygon: &[Point], area: f64| {
        (polygon_area(polygon).abs() - area).abs() <= area.max(1.0) * 1e-6
    };
    if let Some(profile_curves) = profile["curves"].as_array().filter(|ids| !ids.is_empty()) {
        // Each profile owns a separate loop. The same divider can appear in
        // two profiles, so ordering all connected sketch lines together fails.
        let ids: HashSet<&str> = profile_curves
            .iter()
            .map(Value::as_str)
            .collect::<Option<_>>()
            .ok_or_else(unmapped)?;
        let segments = collect_segments(curves, points, Some(&ids))?;
        if segments.len() < 3 || segments.len() != ids.len() {
            return Err(unmapped());
        }
        let polygon = order_closed_loop(segments).map_err(|_| unmapped())?;
        if !valid_polygon(&polygon) || area.is_some_and(|area| !area_matches(&polygon, area)) {
            return Err(unmapped());
        }
        return Ok(polygon);
    }

    let area = area.ok_or_else(unmapped)?;
    let mut matches = loops
        .iter()
        .filter(|outline| area_matches(&outline.polygon, area));
    let outline = matches.next().ok_or_else(unmapped)?;
    if matches.next().is_some() {
        return Err(unmapped());
    }
    Ok(outline.polygon.clone())
}

fn anchor_point(
    fill_area: &[Vec<Point>],
    selected_anchor: Option<Point>,
    args: &Parameters,
    rotation_deg: f64,
) -> Result<Point, PluginError> {
    let (min_x, min_y, max_x, max_y) = fill_area.iter().flatten().fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |(min_x, min_y, max_x, max_y), p| {
            (
                min_x.min(p.x),
                min_y.min(p.y),
                max_x.max(p.x),
                max_y.max(p.y),
            )
        },
    );
    // At a corner, translate the cell inward by its rotated half-extents so
    // the hexagon's outermost points touch the corresponding boundary sides.
    let hexagon = geometry::unit_hexagon(args.orientation, rotation_deg);
    let half_width = hexagon
        .iter()
        .map(|point| point.x.abs())
        .fold(0.0, f64::max)
        * args.across_flats_mm;
    let half_height = hexagon
        .iter()
        .map(|point| point.y.abs())
        .fold(0.0, f64::max)
        * args.across_flats_mm;
    let base = match args.anchor_mode {
        AnchorMode::Center => Point { x: (min_x + max_x) / 2.0, y: (min_y + max_y) / 2.0 },
        AnchorMode::SelectedPoint => selected_anchor.ok_or_else(|| selection_error("Select exactly one sketch point before running the generator with Selected sketch point as the anchor."))?,
        AnchorMode::BottomLeft => Point { x: min_x + half_width, y: min_y + half_height },
        AnchorMode::BottomRight => Point { x: max_x - half_width, y: min_y + half_height },
        AnchorMode::TopLeft => Point { x: min_x + half_width, y: max_y - half_height },
        AnchorMode::TopRight => Point { x: max_x - half_width, y: max_y - half_height },
    };
    Ok(Point {
        x: base.x + args.offset_x_mm,
        y: base.y + args.offset_y_mm,
    })
}

fn collect_segments(
    curves: &[Value],
    points: &HashMap<String, Point>,
    selected: Option<&HashSet<&str>>,
) -> Result<Vec<Segment>, PluginError> {
    let mut segments = Vec::new();
    for curve in curves {
        let Some(id) = curve["id"].as_str() else {
            continue;
        };
        if selected.is_some_and(|ids| !ids.contains(id)) {
            continue;
        }
        let kind = curve["kind"]
            .as_str()
            .or_else(|| curve["type"].as_str())
            .or_else(|| curve["curve"].as_str())
            .unwrap_or("");
        if !kind.is_empty() && kind != "line" && kind != "Line" {
            if selected.is_some() {
                return Err(selection_error(
                    "Only straight sketch lines are supported for a boundary.",
                ));
            }
            continue;
        }
        if curve["construction"].as_bool() == Some(true) {
            continue;
        }
        if let Some((a, b)) = curve_endpoints(curve, points) {
            segments.push(Segment {
                id: id.to_owned(),
                a,
                b,
            });
        } else if selected.is_some() {
            return Err(PluginError::Trap(format!(
                "Could not read endpoints for selected boundary line {id}"
            )));
        }
    }
    Ok(segments)
}

fn closed_line_loops(segments: Vec<Segment>) -> Vec<BoundaryLoop> {
    let mut remaining = segments;
    let mut loops = Vec::new();
    while !remaining.is_empty() {
        let mut component = vec![remaining.remove(0)];
        loop {
            let endpoints: Vec<Point> = component
                .iter()
                .flat_map(|segment| [segment.a, segment.b])
                .collect();
            let Some(index) = remaining.iter().position(|segment| {
                endpoints
                    .iter()
                    .any(|point| near(*point, segment.a) || near(*point, segment.b))
            }) else {
                break;
            };
            component.push(remaining.remove(index));
        }
        let curve_ids = component.iter().map(|segment| segment.id.clone()).collect();
        if let Ok(polygon) = order_closed_loop(component) {
            if valid_polygon(&polygon) {
                loops.push(BoundaryLoop { polygon, curve_ids });
            }
        }
    }
    loops
}

fn valid_polygon(polygon: &[Point]) -> bool {
    polygon.len() >= 3 && polygon_area(polygon).abs() > 1e-8
}

fn point_positions(sketch: &Value) -> HashMap<String, Point> {
    let mut map = HashMap::new();
    if let Some(rows) = sketch["points"].as_array() {
        for row in rows {
            let id = row["id"].as_str().or_else(|| row["name"].as_str());
            let position = ["position", "at", "point", "coordinates", "xy"]
                .iter()
                .find_map(|key| coordinate(&row[*key]))
                .or_else(|| coordinate(row));
            if let (Some(id), Some(position)) = (id, position) {
                map.insert(id.to_owned(), position);
            }
        }
    }
    map
}

fn coordinate(value: &Value) -> Option<Point> {
    if let Some(pair) = value.as_array().filter(|pair| pair.len() >= 2) {
        return Some(Point {
            x: pair[0].as_f64()?,
            y: pair[1].as_f64()?,
        });
    }
    Some(Point {
        x: value["x"].as_f64()?,
        y: value["y"].as_f64()?,
    })
}

fn sketch_position(position: &Value, plane: &Value) -> Option<Point> {
    let point = coordinate(position)?;
    let Some(z) = position[2].as_f64().or_else(|| position["z"].as_f64()) else {
        return Some(point);
    };
    // selection.get reports world coordinates for sketch points and midpoints.
    let world = [point.x, point.y, z];
    let project = |axis: &Value| -> Option<f64> {
        let mut value = 0.0;
        for (index, coordinate) in world.iter().enumerate() {
            value += (coordinate - plane["origin"][index].as_f64()?) * axis[index].as_f64()?;
        }
        Some(value)
    };
    Some(Point {
        x: project(&plane["x_dir"])?,
        y: project(&plane["y_dir"])?,
    })
}

fn endpoint(curve: &Value, keys: &[&str], points: &HashMap<String, Point>) -> Option<Point> {
    for key in keys {
        let value = &curve[*key];
        if let Some(point) = coordinate(value) {
            return Some(point);
        }
        if let Some(id) = value.as_str().and_then(|id| points.get(id)) {
            return Some(*id);
        }
        if let Some(id) = value["id"].as_str().and_then(|id| points.get(id)) {
            return Some(*id);
        }
    }
    None
}

fn curve_endpoints(curve: &Value, points: &HashMap<String, Point>) -> Option<(Point, Point)> {
    if let Some(list) = curve["points"].as_array().filter(|list| list.len() == 2) {
        let point = |value: &Value| {
            coordinate(value)
                .or_else(|| value.as_str().and_then(|id| points.get(id).copied()))
                .or_else(|| value["id"].as_str().and_then(|id| points.get(id).copied()))
        };
        if let (Some(a), Some(b)) = (point(&list[0]), point(&list[1])) {
            return Some((a, b));
        }
    }
    Some((
        endpoint(curve, &["start", "a", "from", "p1"], points)?,
        endpoint(curve, &["end", "b", "to", "p2"], points)?,
    ))
}

fn order_closed_loop(mut segments: Vec<Segment>) -> Result<Vec<Point>, PluginError> {
    let first = segments.remove(0);
    let start = first.a;
    let mut current = first.b;
    let mut polygon = vec![start, current];
    while !segments.is_empty() {
        let Some(index) = segments
            .iter()
            .position(|segment| near(segment.a, current) || near(segment.b, current))
        else {
            return Err(selection_error(
                "The selected lines do not form one connected closed outline.",
            ));
        };
        let segment = segments.remove(index);
        current = if near(segment.a, current) {
            segment.b
        } else {
            segment.a
        };
        if near(current, start) {
            if !segments.is_empty() {
                return Err(selection_error(
                    "Select exactly one closed outline, without extra or nested boundary lines.",
                ));
            }
            break;
        }
        polygon.push(current);
    }
    if !near(current, start) {
        return Err(selection_error(
            "The selected lines do not form a closed outline.",
        ));
    }
    Ok(polygon)
}

fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).hypot(a.y - b.y) <= 1e-5
}

fn selection_error(reason: &str) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: "selection".into(),
        reason: reason.into(),
    })
}

fn field_error(field: &str, reason: &str) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.into(),
    })
}

fn selection_kind(item: &Value) -> &str {
    item["kind"]
        .as_str()
        .or_else(|| item["type"].as_str())
        .unwrap_or("")
}

fn create_face_sketch(face: &Value) -> Result<(u64, Value, String), PluginError> {
    let body = face["body"].as_str().filter(|name| !name.trim().is_empty());
    let index = face["index"].as_u64();
    let point = face["point"].as_array().filter(|point| {
        point.len() == 3 && point.iter().all(|coordinate| coordinate.as_f64().is_some())
    });
    let (Some(body), Some(index), Some(point)) = (body, index, point) else {
        return Err(selection_error(
            "Could not read the picked face reference. Reselect one planar face and try again.",
        ));
    };
    if point.iter().any(|coordinate| {
        coordinate
            .as_f64()
            .is_none_or(|coordinate| !coordinate.is_finite())
    }) {
        return Err(selection_error(
            "The picked face reference contains an invalid position. Reselect the face and try again.",
        ));
    }

    let face_list = run("model.faces", json!({"body":body}))?;
    let face_info = face_list["faces"]
        .as_array()
        .and_then(|faces| {
            faces
                .iter()
                .find(|face| face["index"].as_u64() == Some(index))
        })
        .ok_or_else(|| {
            selection_error(
                "SolidCraft could not inspect the picked face. Reselect an exact planar face and try again.",
            )
        })?;
    if face_info["exact"].as_bool() != Some(true) || vector3(&face_info["plane_normal"]).is_none() {
        return Err(selection_error(
            "Honeycomb face placement supports exact planar faces with straight boundaries. Select a flat, exact face.",
        ));
    }
    let selected_normal = vector3(&face_info["plane_normal"]).unwrap();

    let mut face_plane = json!({
        "face": point,
        "body": body,
        "index": index,
        "fixed": false
    });
    if let Some(path) = face["path"]
        .as_array()
        .or_else(|| face["occurrence_path"].as_array())
        .filter(|path| !path.is_empty())
    {
        face_plane["path"] = json!(path);
    }

    let created = run(
        "sketch.create",
        json!({
            "plane": face_plane,
            "project_edges": true,
            "activate_part": true,
            "name": "Honeycomb on Face"
        }),
    )
    .map_err(|error| match error {
        PluginError::CommandFailed(failure) => PluginError::InvalidInput(FieldFailure {
            field: "source_selection".into(),
            reason: format!(
                "Select one exact planar face that can hold an associative sketch. SolidCraft could not attach to this face: {}",
                failure.reason
            ),
        }),
        error => error,
    })?;

    if created["attachment"].as_str() != Some("exact_face") {
        return Err(selection_error(
            "SolidCraft did not create an associative face attachment. Choose another exact planar face.",
        ));
    }
    let sketch_id = created["sketch"].as_u64().ok_or_else(|| {
        PluginError::Trap("sketch.create did not return the attached sketch id".into())
    })?;
    let sketch = run("sketch.inspect", json!({"sketch":sketch_id}))?;
    let local_plane = &sketch["plane"];
    let origin = vector3(&local_plane["origin"])
        .ok_or_else(|| PluginError::Trap("sketch.inspect returned no local plane origin".into()))?;
    let x_dir = vector3(&local_plane["x_dir"])
        .ok_or_else(|| PluginError::Trap("sketch.inspect returned no local X axis".into()))?;
    let y_dir = vector3(&local_plane["y_dir"])
        .ok_or_else(|| PluginError::Trap("sketch.inspect returned no local Y axis".into()))?;
    let normal = cross3(x_dir, y_dir);
    let x_length = dot3(x_dir, x_dir).sqrt();
    let y_length = dot3(y_dir, y_dir).sqrt();
    if (x_length - 1.0).abs() > 1e-6
        || (y_length - 1.0).abs() > 1e-6
        || dot3(x_dir, y_dir).abs() > 1e-6
        || (dot3(normal, normal).sqrt() - 1.0).abs() > 1e-6
    {
        return Err(PluginError::Trap(
            "The attached sketch did not provide an orthonormal local coordinate system".into(),
        ));
    }

    let world_plane = &sketch["world_plane"];
    let world_x = vector3(&world_plane["x_dir"]).unwrap_or(x_dir);
    let world_y = vector3(&world_plane["y_dir"]).unwrap_or(y_dir);
    let world_normal = cross3(world_x, world_y);
    if dot3(world_normal, selected_normal) < 1.0 - 1e-5 {
        return Err(selection_error(
            "The attached sketch normal does not match the selected face normal. Choose another face so positive Extrude points away from the face.",
        ));
    }

    let frame = json!({
        "local": {"origin": origin, "x_dir": x_dir, "y_dir": y_dir, "normal": normal},
        "world": {
            "origin": world_plane["origin"],
            "x_dir": world_x,
            "y_dir": world_y,
            "normal": world_normal
        }
    });
    let face_name = face["name"]
        .as_str()
        .unwrap_or("selected planar face")
        .to_owned();
    Ok((sketch_id, frame, face_name))
}

fn read_face_boundary(sketch_id: u64) -> Result<Boundary, PluginError> {
    let sketch = run("sketch.inspect", json!({"sketch":sketch_id}))?;
    let world_plane = &sketch["world_plane"];
    let curves = sketch["curves"].as_array().ok_or_else(|| {
        PluginError::Trap("sketch.inspect did not return the attached face boundary curves".into())
    })?;
    let projected: Vec<_> = curves
        .iter()
        .filter(|curve| curve["construction"].as_bool() != Some(true))
        .collect();
    if projected.is_empty() {
        return Err(selection_error(
            "SolidCraft could not project the selected face boundary into the attached sketch.",
        ));
    }
    if projected
        .iter()
        .any(|curve| curve["type"].as_str() != Some("line"))
    {
        return Err(selection_error(
            "Face placement currently supports planar faces with straight-edged boundaries. Use the XY sketch workflow for curved outlines.",
        ));
    }
    let points = point_positions(&sketch);
    let segments = collect_segments(curves, &points, None)?;
    if segments.len() != projected.len() {
        return Err(selection_error(
            "The selected face boundary contains an unsupported edge. Choose a planar face bounded by straight edges.",
        ));
    }
    let outlines = closed_line_loops(segments);
    if outlines.len() != 1 {
        return Err(selection_error(
            "Face placement currently supports one straight-edged outer loop and no inner loops. Use the XY sketch workflow for faces with holes or multiple loops.",
        ));
    }
    Ok(Boundary {
        sketch_id: Some(sketch_id),
        sketch_name: sketch["name"]
            .as_str()
            .unwrap_or("Honeycomb on Face")
            .to_owned(),
        polygons: vec![outlines.into_iter().next().unwrap().polygon],
        selected_anchor: None,
        alignment_plane: (vector3(&world_plane["x_dir"]).is_some()
            && vector3(&world_plane["y_dir"]).is_some())
        .then(|| world_plane.clone()),
    })
}

fn edge_aligned_rotation(
    edge: &Value,
    plane: &Value,
    orientation: Orientation,
    existing_rotation: f64,
    adjustment: f64,
    destination_sketch_id: Option<u64>,
) -> Result<f64, PluginError> {
    if !adjustment.is_finite() || !(-180.0..=180.0).contains(&adjustment) {
        return Err(field_error(
            "alignment_adjustment_deg",
            "Alignment adjustment must be between −180° and 180°.",
        ));
    }
    let (start, end, measured_length) = match selection_kind(edge) {
        "edge" => {
            if [
                "occurrence",
                "occurrence_path",
                "instance_path",
                "component_path",
                "path",
            ]
            .iter()
            .any(|key| {
                edge.get(*key).is_some_and(|value| match value {
                    Value::Array(items) => !items.is_empty(),
                    Value::Null => false,
                    _ => true,
                })
            }) {
                return Err(field_error(
                    "alignment_edge",
                    "Alignment to component-occurrence edges is not supported. Select an edge on a root-level body.",
                ));
            }
            let body = edge["body"].as_str().ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "The selected model edge has no body reference. Reselect the edge.",
                )
            })?;
            let index = edge["index"].as_u64().ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "The selected model edge has no index. Reselect the edge.",
                )
            })?;
            let edges = run("model.edges", json!({"body":body}))?;
            let found = edges["edges"]
                .as_array()
                .and_then(|list| {
                    list.iter()
                        .find(|item| item["index"].as_u64() == Some(index))
                })
                .ok_or_else(|| {
                    field_error(
                        "alignment_edge",
                        "The selected model edge is no longer available. Reselect it.",
                    )
                })?;
            (
                vector3(&found["start"]),
                vector3(&found["end"]),
                found["length"].as_f64(),
            )
        }
        "sketch_curve" | "external_sketch_curve" => {
            let sketch_id = edge["sketch"]
                .as_u64()
                .or_else(|| edge["sketch"]["id"].as_u64())
                .ok_or_else(|| {
                    field_error(
                        "alignment_edge",
                        "The selected sketch line has no sketch reference. Reselect it.",
                    )
                })?;
            let curve_id = edge["id"].as_str().ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "The selected sketch line has no curve reference. Reselect it.",
                )
            })?;
            let sketch = run("sketch.inspect", json!({"sketch":sketch_id}))?;
            if destination_sketch_id.is_some() && destination_sketch_id != Some(sketch_id) {
                return Err(field_error(
                    "alignment_edge",
                    "Cross-sketch alignment is not supported. Select a straight line from the boundary sketch.",
                ));
            }
            let curves = sketch["curves"].as_array().ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "Could not inspect the selected sketch line.",
                )
            })?;
            let curve = curves
                .iter()
                .find(|curve| curve["id"].as_str() == Some(curve_id))
                .ok_or_else(|| {
                    field_error(
                        "alignment_edge",
                        "The selected sketch line is no longer available. Reselect it.",
                    )
                })?;
            let curve_kind = curve["kind"]
                .as_str()
                .or_else(|| curve["type"].as_str())
                .or_else(|| curve["curve"].as_str())
                .unwrap_or("");
            if !geometry::is_straight_line_kind(curve_kind) {
                return Err(field_error(
                    "alignment_edge",
                    "Only straight sketch lines can be used for alignment.",
                ));
            }
            let points = point_positions(&sketch);
            let (a, b) = curve_endpoints(curve, &points).ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "The selected sketch line has no usable endpoints.",
                )
            })?;
            let Some((source_x, source_y)) = sketch_direction_axes(&sketch) else {
                return Err(field_error(
                    "alignment_edge",
                    "Could not determine the selected line sketch's world frame.",
                ));
            };
            let (Some(destination_x), Some(destination_y)) =
                (vector3(&plane["x_dir"]), vector3(&plane["y_dir"]))
            else {
                return Err(field_error(
                    "alignment_edge",
                    "Could not determine the destination sketch world frame.",
                ));
            };
            return geometry::aligned_rotation(
                [b.x - a.x, b.y - a.y],
                source_x,
                source_y,
                destination_x,
                destination_y,
                orientation,
                existing_rotation,
                adjustment,
            )
            .ok_or_else(|| {
                field_error(
                    "alignment_edge",
                    "The selected line has no usable direction in the destination sketch plane.",
                )
            });
        }
        _ => {
            return Err(field_error(
                "alignment_edge",
                "Choose one straight sketch line or model edge.",
            ))
        }
    };
    let (Some(start), Some(end)) = (start, end) else {
        return Err(field_error(
            "alignment_edge",
            "The selected edge is not a finite straight edge.",
        ));
    };
    let length = measured_length.ok_or_else(|| {
        field_error(
            "alignment_edge",
            "Could not measure the selected model edge. Reselect it.",
        )
    })?;
    let chord = (end[0] - start[0])
        .hypot(end[1] - start[1])
        .hypot(end[2] - start[2]);
    if !length.is_finite() || (length - chord).abs() > length.max(chord) * 1e-6 {
        return Err(field_error(
            "alignment_edge",
            "Only straight model edges can be used for alignment.",
        ));
    }
    let (Some(x_axis), Some(y_axis)) = (vector3(&plane["x_dir"]), vector3(&plane["y_dir"])) else {
        return Err(field_error(
            "alignment_edge",
            "The local sketch frame is incomplete.",
        ));
    };
    let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let x = dot3(delta, x_axis);
    let y = dot3(delta, y_axis);
    geometry::aligned_rotation(
        [x, y],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        orientation,
        existing_rotation,
        adjustment,
    )
    .ok_or_else(|| {
        field_error(
            "alignment_edge",
            "This edge has no usable direction in the sketch plane. Choose an edge that is not perpendicular to the plane.",
        )
    })
}

fn vector3(value: &Value) -> Option<[f64; 3]> {
    let coordinates = value
        .as_array()
        .filter(|coordinates| coordinates.len() == 3)?;
    Some([
        coordinates[0].as_f64()?,
        coordinates[1].as_f64()?,
        coordinates[2].as_f64()?,
    ])
}

fn sketch_direction_axes(sketch: &Value) -> Option<([f64; 3], [f64; 3])> {
    let local = &sketch["plane"];
    let local_axes = (vector3(&local["x_dir"])?, vector3(&local["y_dir"])?);
    let world = &sketch["world_plane"];
    let world_axes = vector3(&world["x_dir"]).zip(vector3(&world["y_dir"]));
    geometry::direction_axes(world_axes, local_axes, true)
}

fn alignment_plane(sketch: &Value, allow_xy_fallback: bool) -> Option<Value> {
    let local = &sketch["plane"];
    let local_axes = (vector3(&local["x_dir"])?, vector3(&local["y_dir"])?);
    let world = &sketch["world_plane"];
    let world_axes = vector3(&world["x_dir"]).zip(vector3(&world["y_dir"]));
    let (x_dir, y_dir) = geometry::direction_axes(world_axes, local_axes, allow_xy_fallback)?;
    Some(if world_axes.is_some() {
        world.clone()
    } else {
        json!({"x_dir": x_dir, "y_dir": y_dir})
    })
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add_parameter(name: &str, value: f64, comment: &str) -> Result<(), PluginError> {
    run(
        "parameters.add",
        json!({
            "name":name,
            "expression":format!("{value} mm"),
            "unit":"mm",
            "comment":comment,
        }),
    )?;
    Ok(())
}

fn check_cancelled() -> Result<(), PluginError> {
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    Ok(())
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    check_cancelled()?;
    let output = commands::run(command, &args.to_string())?;
    serde_json::from_str(&output).map_err(|e| {
        PluginError::Trap(format!(
            "SolidCraft returned invalid JSON for {command}: {e}"
        ))
    })
}

export!(HoneycombPlugin);
