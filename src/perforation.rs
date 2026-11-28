use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PerforatePlateInput {
    targets: Vec<Value>,
    profiles: Vec<Value>,
    cell_size: String,
    web_thickness: String,
    rotation: String,
    orientation: String,
    through_all: bool,
    cut_depth: String,
    cut_direction: String,
    boundary_mode: String,
    keepout_boundary_mode: String,
    whole_cell_clearance: String,
}

impl Default for PerforatePlateInput {
    fn default() -> Self {
        Self {
            targets: Vec::new(),
            profiles: Vec::new(),
            cell_size: "10 mm".into(),
            web_thickness: "1 mm".into(),
            rotation: "0 deg".into(),
            orientation: "Flat top".into(),
            through_all: false,
            cut_depth: "5 mm".into(),
            cut_direction: "positive".into(),
            boundary_mode: "snap".into(),
            keepout_boundary_mode: "same".into(),
            whole_cell_clearance: "0 mm".into(),
        }
    }
}

impl PerforatePlateInput {
    pub fn command_params(&self) -> Result<Value, (String, String)> {
        validate_length("cell_size", &self.cell_size, 0.001)?;
        validate_length("web_thickness", &self.web_thickness, 0.001)?;
        validate_expression("rotation", &self.rotation)?;
        validate_choice(
            "orientation",
            &self.orientation,
            &["Flat top", "Pointy top"],
        )?;
        if !self.through_all {
            validate_length("cut_depth", &self.cut_depth, f64::MIN_POSITIVE)?;
        }
        validate_choice(
            "cut_direction",
            &self.cut_direction,
            &["positive", "negative", "symmetric"],
        )?;
        validate_choice(
            "boundary_mode",
            &self.boundary_mode,
            &["whole", "snap", "free"],
        )?;
        validate_choice(
            "keepout_boundary_mode",
            &self.keepout_boundary_mode,
            &["same", "whole", "snap", "free"],
        )?;

        let targets = selected_body_names(&self.targets)?;
        let (sketch, profiles) = selected_profiles(&self.profiles)?;

        let margin = if self.boundary_mode == "whole" {
            validate_length("whole_cell_clearance", &self.whole_cell_clearance, 0.0)?;
            Some(Value::String(self.whole_cell_clearance.clone()))
        } else if is_zero_length(&self.whole_cell_clearance) {
            None
        } else {
            return Err((
                "whole_cell_clearance".into(),
                "Whole-cell clearance applies only with “Whole cells inside the field”. Set it to 0 mm or choose that boundary mode.".into(),
            ));
        };

        let keepout_clip = match self.keepout_boundary_mode.as_str() {
            "same" => None,
            mode => Some(mode),
        };

        let angle = if self.orientation == "Pointy top" {
            format!("({}) + 30 deg", self.rotation)
        } else {
            self.rotation.clone()
        };
        let mut params = json!({
            "name": "Perforate Plate",
            "mode": "cut",
            "shape": "hexagon",
            "size": self.cell_size,
            "web": self.web_thickness,
            "angle": angle,
            "direction": self.cut_direction,
            "through_all": self.through_all,
            "depth": if self.through_all { Value::Null } else { json!(self.cut_depth) },
            "clip": self.boundary_mode,
            "sketch": sketch,
            "profiles": profiles,
            "targets": targets,
        });

        if let Some(margin) = margin {
            params["margin"] = margin;
        }
        if let Some(keepout_clip) = keepout_clip {
            params["keepout_clip"] = json!(keepout_clip);
        }
        Ok(params)
    }
}

pub fn parse(input: &str) -> Result<PerforatePlateInput, serde_json::Error> {
    serde_json::from_str(input)
}

pub fn command_failure(reason: &str) -> (String, String) {
    let lower = reason.to_ascii_lowercase();
    if lower.contains("cell")
        && (lower.contains("more than") || lower.contains("maximum") || lower.contains("limit"))
    {
        return (
            "cell_size".into(),
            format!(
                "SolidCraft rejected the requested Cell Grid layout. {reason}. Increase cell size or web thickness, or select a smaller perforation field. The requested values were not changed."
            ),
        );
    }

    let field = if lower.contains("profile") || lower.contains("sketch") {
        "profiles"
    } else if lower.contains("body") || lower.contains("target") {
        "targets"
    } else if lower.contains("depth") || lower.contains("through") || lower.contains("direction") {
        "cut_depth"
    } else if lower.contains("web") {
        "web_thickness"
    } else if lower.contains("size") || lower.contains("cell") {
        "cell_size"
    } else {
        "boundary_mode"
    };
    (
        field.into(),
        format!(
            "Cell Grid could not create this perforation: {reason}. Check that the selected sketch intersects the selected body, then review the indicated field and boundary settings."
        ),
    )
}

fn selected_body_names(targets: &[Value]) -> Result<Vec<String>, (String, String)> {
    if targets.is_empty() {
        return Err((
            "targets".into(),
            "Select at least one target body to perforate.".into(),
        ));
    }

    let mut names = Vec::with_capacity(targets.len());
    for target in targets {
        let kind = target["type"].as_str().or_else(|| target["kind"].as_str());
        let name = target["name"]
            .as_str()
            .filter(|name| !name.trim().is_empty());
        if kind != Some("body") || name.is_none() {
            return Err((
                "targets".into(),
                "The target picker must contain body selections. Clear it and select the body or bodies to perforate.".into(),
            ));
        }
        let name = name.unwrap();
        if names.iter().any(|existing| existing == name) {
            return Err((
                "targets".into(),
                format!(
                    "Body “{name}” is selected more than once. Remove the duplicate body pick."
                ),
            ));
        }
        names.push(name.to_owned());
    }
    Ok(names)
}

fn selected_profiles(profiles: &[Value]) -> Result<(u64, Vec<u64>), (String, String)> {
    if profiles.is_empty() {
        return Err((
            "profiles".into(),
            "Select at least one closed sketch profile for the perforation field.".into(),
        ));
    }

    let mut sketch = None;
    let mut indices = Vec::with_capacity(profiles.len());
    for profile in profiles {
        let kind = profile["type"]
            .as_str()
            .or_else(|| profile["kind"].as_str());
        let this_sketch = profile["sketch"].as_u64();
        let index = profile["index"].as_u64();
        if kind != Some("profile") || this_sketch.is_none() || index.is_none() {
            return Err((
                "profiles".into(),
                "The profile picker must contain closed sketch-profile selections. Clear it and select the field profile(s) again.".into(),
            ));
        }
        let this_sketch = this_sketch.unwrap();
        if sketch.is_some_and(|selected| selected != this_sketch) {
            return Err((
                "profiles".into(),
                "Cell Grid uses one sketch per feature. Select all field and keep-out profiles from the same sketch.".into(),
            ));
        }
        sketch = Some(this_sketch);
        let index = index.unwrap();
        if indices.contains(&index) {
            return Err((
                "profiles".into(),
                format!("Sketch profile {index} is selected more than once. Remove the duplicate profile pick."),
            ));
        }
        indices.push(index);
    }

    Ok((sketch.unwrap(), indices))
}

fn validate_expression(field: &str, value: &str) -> Result<(), (String, String)> {
    if value.trim().is_empty() {
        return Err((
            field.into(),
            "Enter a value or a SolidCraft expression.".into(),
        ));
    }
    Ok(())
}

fn validate_length(field: &str, value: &str, minimum: f64) -> Result<(), (String, String)> {
    validate_expression(field, value)?;
    if let Some(value) = parse_mm_literal(value) {
        if !value.is_finite() || value < minimum {
            let minimum_text = if minimum == 0.0 {
                "0 mm or greater".to_owned()
            } else {
                format!("at least {minimum} mm")
            };
            return Err((
                field.into(),
                format!(
                    "Enter a length {minimum_text}, or a valid expression that evaluates to one."
                ),
            ));
        }
    }
    Ok(())
}

fn parse_mm_literal(value: &str) -> Option<f64> {
    let value = value.trim();
    let value = value
        .strip_suffix("mm")
        .or_else(|| value.strip_suffix("MM"))
        .unwrap_or(value)
        .trim();
    value.parse().ok()
}

fn is_zero_length(value: &str) -> bool {
    parse_mm_literal(value).is_some_and(|value| value == 0.0)
}

fn validate_choice(field: &str, value: &str, choices: &[&str]) -> Result<(), (String, String)> {
    if choices.contains(&value) {
        Ok(())
    } else {
        Err((
            field.into(),
            format!("Choose one of: {}.", choices.join(", ")),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input() -> PerforatePlateInput {
        parse(
            r#"{
                "targets":[{"type":"body","name":"Plate"}],
                "profiles":[{"type":"profile","sketch":12,"index":0}],
                "cell_size":"10 mm",
                "web_thickness":"1.2 mm",
                "rotation":"30 deg",
                "cut_depth":"4 mm",
                "boundary_mode":"whole",
                "whole_cell_clearance":"2 mm"
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn maps_picks_and_expressions_to_native_cell_grid_fields() {
        let mut input = sample_input();
        input.cell_size = "plate_thickness / 8".into();
        input.web_thickness = "web".into();
        input.rotation = "rotation / 2".into();
        let params = input.command_params().unwrap();
        assert_eq!(params["targets"], json!(["Plate"]));
        assert_eq!(params["sketch"], 12);
        assert_eq!(params["profiles"], json!([0]));
        assert_eq!(params["shape"], "hexagon");
        assert_eq!(params["size"], "plate_thickness / 8");
        assert_eq!(params["web"], "web");
        assert_eq!(params["angle"], "rotation / 2");
        assert_eq!(params["depth"], "4 mm");
        assert_eq!(params["clip"], "whole");
        assert_eq!(params["margin"], "2 mm");
        assert_eq!(params["keepout_clip"], Value::Null);
    }

    #[test]
    fn through_all_omits_depth_and_follows_the_field_boundary_for_keepouts() {
        let mut input = sample_input();
        input.through_all = true;
        input.boundary_mode = "free".into();
        input.keepout_boundary_mode = "snap".into();
        input.whole_cell_clearance = "0 mm".into();
        let params = input.command_params().unwrap();
        assert_eq!(params["through_all"], true);
        assert!(params["depth"].is_null());
        assert_eq!(params["clip"], "free");
        assert_eq!(params["keepout_clip"], "snap");
        assert!(!params.as_object().unwrap().contains_key("margin"));
    }

    #[test]
    fn orientation_adds_a_base_angle_without_changing_flat_top_defaults() {
        let mut input = sample_input();
        assert_eq!(input.command_params().unwrap()["angle"], "30 deg");
        input.orientation = "Pointy top".into();
        assert_eq!(
            input.command_params().unwrap()["angle"],
            "(30 deg) + 30 deg"
        );
    }

    #[test]
    fn rejects_profiles_from_more_than_one_sketch() {
        let mut input = sample_input();
        input
            .profiles
            .push(json!({"type":"profile","sketch":13,"index":1}));
        let (field, reason) = input.command_params().unwrap_err();
        assert_eq!(field, "profiles");
        assert!(reason.contains("one sketch"));
    }

    #[test]
    fn switching_boundary_mode_with_retained_clearance_is_rejected() {
        let mut input = sample_input();
        input.boundary_mode = "free".into();
        let (field, reason) = input.command_params().unwrap_err();
        assert_eq!(field, "whole_cell_clearance");
        assert!(reason.contains("only with"));
    }

    #[test]
    fn rejects_empty_picks_and_nonpositive_literal_dimensions() {
        let mut input = sample_input();
        input.targets.clear();
        assert_eq!(input.command_params().unwrap_err().0, "targets");

        let mut input = sample_input();
        input.web_thickness = "0 mm".into();
        assert_eq!(input.command_params().unwrap_err().0, "web_thickness");
    }

    #[test]
    fn cell_limit_errors_suggest_changes_without_rewriting_inputs() {
        let (field, reason) = command_failure(
            "the grid has 5323 cells, more than the 250 a cell grid cuts: use larger cells or a smaller field",
        );
        assert_eq!(field, "cell_size");
        assert!(reason.contains("5323"));
        assert!(reason.contains("were not changed"));
    }
}
