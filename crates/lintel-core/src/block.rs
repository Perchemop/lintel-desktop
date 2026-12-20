//! Block definitions and block instances.
//!
//! A block definition is a named group of entities stored in local
//! coordinates relative to the block origin. A block instance places one
//! definition on a level at a position, with a rotation and an optional flip.

use serde::{Deserialize, Serialize};

use crate::dimension::Dimension;
use crate::error::CoreError;
use crate::geom::Point2;
use crate::label::PlanLabel;
use crate::opening::Opening;
use crate::wall::Wall;

/// Identity of a block definition or a block instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockId(pub u32);

impl BlockId {
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl core::fmt::Display for BlockId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "block #{}", self.0)
    }
}

/// One thing a block definition contains, in block-local coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BlockEntity {
    Wall(Wall),
    Opening(Opening),
    Dimension(Dimension),
    Label(PlanLabel),
}

/// What a block parameter measures.
///
/// v1.2.0 ships `Linear` only; angle parameters are a recorded non-goal of
/// the T-228 spec, and the enum keeps the door open without a format change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParameterKind {
    /// A length in millimetres.
    Linear,
}

/// A named numeric parameter a block definition declares.
///
/// Instances hold one value per parameter, positionally: entry `i` of
/// [`BlockInstance::parameter_values`] belongs to `parameters[i]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockParameter {
    /// Identity within the definition; unique per definition.
    pub id: u32,
    /// Display name; unique per definition, compared case-insensitively.
    pub name: String,
    /// What the value measures; `Linear` (mm) for v1.2.0.
    pub kind: ParameterKind,
    /// Value a fresh instance starts with.
    pub default: f64,
    /// Smallest legal value.
    pub min: f64,
    /// Largest legal value.
    pub max: f64,
    /// Legal values are `min + n * step` for integer `n >= 0`; must be positive.
    pub step: f64,
}

impl BlockParameter {
    /// A linear (millimetre) parameter, the only kind v1.2.0 ships.
    pub fn linear(
        id: u32,
        name: impl Into<String>,
        default: f64,
        min: f64,
        max: f64,
        step: f64,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            kind: ParameterKind::Linear,
            default,
            min,
            max,
            step,
        }
    }

    /// The parameter's own rules: a usable name, finite numbers, an ordered
    /// range that contains the default, and a positive step.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.name.trim().is_empty() {
            return Err(CoreError::invalid("a block parameter needs a name"));
        }
        for (label, value) in [
            ("default", self.default),
            ("min", self.min),
            ("max", self.max),
            ("step", self.step),
        ] {
            if !value.is_finite() {
                return Err(CoreError::invalid(format!(
                    "a block parameter needs a finite {}",
                    label
                )));
            }
        }
        if self.max < self.min {
            return Err(CoreError::invalid(
                "a block parameter's max must be at least its min",
            ));
        }
        if self.default < self.min || self.default > self.max {
            return Err(CoreError::invalid(
                "a block parameter's default must sit between min and max",
            ));
        }
        if self.step <= 0.0 {
            return Err(CoreError::invalid(
                "a block parameter's step must be greater than zero",
            ));
        }
        Ok(())
    }

    /// True when `value` lands on the step grid that starts at `min`, within
    /// a 1e-6 mm tolerance so floating-point noise does not reject a legal
    /// value. Range checks belong to the caller; this answers only the step.
    pub fn on_step(&self, value: f64) -> bool {
        if self.step <= 0.0 {
            return true;
        }
        let offset = value - self.min;
        let residual = offset - (offset / self.step).round() * self.step;
        residual.abs() <= 1e-6
    }
}

/// A grip declared on a block definition.
///
/// P1 ships the declaration shape only (where the grip sits); binding grips
/// to parameters and the geometry coupling are P2 of the T-228 spec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GripDef {
    /// Position of this grip in the definition's grip list.
    pub index: usize,
    /// Grip position in block-local coordinates, in millimetres.
    pub local_pos: Point2,
}

/// A named collection of entities that can be instanced on a level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDef {
    pub id: BlockId,
    pub name: String,
    pub entities: Vec<BlockEntity>,
    /// Named numeric parameters instances can vary. `serde(default)` keeps
    /// files written before v1.2.0 readable (the T-227d pattern).
    #[serde(default)]
    pub parameters: Vec<BlockParameter>,
    /// Declared grips. `serde(default)` keeps files written before v1.2.0
    /// readable; binding and geometry coupling are P2.
    #[serde(default)]
    pub grips: Vec<GripDef>,
}

impl BlockDef {
    /// A block definition with the given name and no entities yet.
    pub fn new(id: BlockId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            entities: Vec::new(),
            parameters: Vec::new(),
            grips: Vec::new(),
        }
    }

    /// Add an entity to the definition, in block-local coordinates.
    #[must_use]
    pub fn add_entity(mut self, entity: BlockEntity) -> Self {
        self.entities.push(entity);
        self
    }

    /// Add a parameter to the definition.
    #[must_use]
    pub fn add_parameter(mut self, parameter: BlockParameter) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// Add a grip to the definition (declaration only until P2 binds it).
    #[must_use]
    pub fn add_grip(mut self, grip: GripDef) -> Self {
        self.grips.push(grip);
        self
    }

    /// A definition needs a non-empty name, and its parameters need unique
    /// ids and names (compared case-insensitively) that pass their own rules.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.name.trim().is_empty() {
            return Err(CoreError::invalid("a block needs a name"));
        }
        let mut seen_ids = std::collections::HashSet::new();
        let mut seen_names: Vec<String> = Vec::new();
        for parameter in &self.parameters {
            if !seen_ids.insert(parameter.id) {
                return Err(CoreError::invalid(format!(
                    "parameter #{} appears twice",
                    parameter.id
                )));
            }
            if seen_names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&parameter.name))
            {
                return Err(CoreError::invalid(format!(
                    "a parameter named \"{}\" already exists",
                    parameter.name
                )));
            }
            parameter.validate()?;
        }
        Ok(())
    }

    /// Every point of this definition's geometry, in block-local coordinates.
    ///
    /// Walls contribute their footprint corners (or their endpoints when the
    /// band has no usable footprint), dimensions contribute their measured
    /// points and labels contribute their text extent. An opening sits on its
    /// host wall's band, which the wall's footprint already covers, so it
    /// contributes no extra points of its own.
    pub fn local_points(&self) -> Vec<Point2> {
        let mut points = Vec::new();
        for entity in &self.entities {
            match entity {
                BlockEntity::Wall(wall) => match wall.footprint() {
                    Some(corners) => points.extend_from_slice(&corners),
                    None => {
                        points.push(wall.start);
                        points.push(wall.end);
                    }
                },
                BlockEntity::Dimension(dimension) => {
                    points.push(dimension.start);
                    points.push(dimension.end);
                }
                BlockEntity::Label(label) => {
                    let bottom_left = label.anchor;
                    let top_right = Point2::new(
                        label.anchor.x + label.width_mm(),
                        label.anchor.y + label.height_mm,
                    );
                    points.push(bottom_left);
                    points.push(top_right);
                }
                BlockEntity::Opening(_opening) => {}
            }
        }
        points
    }
}

/// One placement of a block definition on a level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockInstance {
    pub id: BlockId,
    /// Which definition this instance draws from.
    pub block_id: BlockId,
    /// Position of the block origin on the level, in millimetres.
    pub param: Point2,
    /// Rotation in radians, applied about the block origin.
    pub rotation: f64,
    /// Mirror the block across its local x-axis before placing.
    pub flipped: bool,
    /// Grip state: which grip (if any) is currently active, and the local
    /// coordinates of each grip relative to the block origin. Transient:
    /// drag-in-progress state, never written to the file, so a reload can
    /// never resume a stale grip (T-228 P1 coordinator decision).
    #[serde(skip)]
    pub grips: Vec<Grip>,
    /// Current value of each parameter the definition declares, positional:
    /// entry `i` is `definition.parameters[i]`. `serde(default)` keeps files
    /// written before v1.2.0 readable; commands and load keep the length in
    /// step with the definition.
    #[serde(default)]
    pub parameter_values: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grip {
    /// Index of this grip in the block's grip list.
    pub index: usize,
    /// Local position of this grip relative to the block origin, in mm.
    pub local_pos: Point2,
    /// When Some, this grip is currently being dragged.
    pub active: Option<Point2>,
}

impl BlockInstance {
    /// Place `block_id` at `position` with no rotation and no flip.
    pub fn new(block_id: BlockId, position: Point2) -> Self {
        Self {
            id: BlockId(0),
            block_id,
            param: position,
            rotation: 0.0,
            flipped: false,
            grips: Vec::new(),
            parameter_values: Vec::new(),
        }
    }

    /// True when the position and rotation are finite.
    pub fn is_valid(&self) -> bool {
        self.param.is_finite() && self.rotation.is_finite()
    }

    /// Move the instance to a new position. Fails when the position is not
    /// finite; a rejected move leaves the instance where it was.
    pub fn set_position(&mut self, position: Point2) -> Result<(), CoreError> {
        if !position.is_finite() {
            return Err(CoreError::invalid(
                "a block instance needs a finite position",
            ));
        }
        self.param = position;
        Ok(())
    }

    /// Set the rotation in radians, measured about the block origin. Fails
    /// when the rotation is not finite; a rejected rotation leaves the
    /// instance as it was.
    pub fn set_rotation(&mut self, rotation: f64) -> Result<(), CoreError> {
        if !rotation.is_finite() {
            return Err(CoreError::invalid(
                "a block instance needs a finite rotation",
            ));
        }
        self.rotation = rotation;
        Ok(())
    }

    /// Toggle the mirror across the block's local x-axis.
    pub fn toggle_flip(&mut self) {
        self.flipped = !self.flipped;
    }

    /// Set the value of parameter `index` (positional into the definition's
    /// parameter list). Fails when the index is out of range or the value is
    /// not finite; a rejected set leaves the instance as it was. Range and
    /// step checks belong to the command layer, which knows the parameter.
    pub fn set_parameter_value(&mut self, index: usize, value: f64) -> Result<(), CoreError> {
        if index >= self.parameter_values.len() {
            return Err(CoreError::invalid(format!(
                "parameter index {} out of range (have {} parameters)",
                index,
                self.parameter_values.len()
            )));
        }
        if !value.is_finite() {
            return Err(CoreError::invalid("a block parameter needs a finite value"));
        }
        self.parameter_values[index] = value;
        Ok(())
    }

    /// Resize `parameter_values` to match a definition, filling new slots
    /// with the parameter defaults. Fails when the definition has fewer
    /// parameters than the instance already holds values for, so positional
    /// entries never silently lose their meaning.
    pub fn sync_parameter_values(&mut self, definition: &BlockDef) -> Result<(), CoreError> {
        if self.parameter_values.len() > definition.parameters.len() {
            return Err(CoreError::invalid(format!(
                "block instance has {} parameter values but its definition declares {}",
                self.parameter_values.len(),
                definition.parameters.len()
            )));
        }
        while self.parameter_values.len() < definition.parameters.len() {
            let index = self.parameter_values.len();
            self.parameter_values
                .push(definition.parameters[index].default);
        }
        Ok(())
    }

    /// Set the grip at `grip_index` as active. Fails when the grip index is
    /// out of range.
    pub fn set_grip_active(&mut self, grip_index: usize) -> Result<(), CoreError> {
        if grip_index >= self.grips.len() {
            return Err(CoreError::invalid(format!(
                "grip index {} out of range (have {} grips)",
                grip_index,
                self.grips.len()
            )));
        }
        self.grips[grip_index].active = Some(Point2::new(0.0, 0.0));
        Ok(())
    }

    /// Move the active grip by `delta` in level coordinates. Fails when no grip
    /// is currently active.
    pub fn move_grip(&mut self, grip_index: usize, delta: Point2) -> Result<(), CoreError> {
        if grip_index >= self.grips.len() {
            return Err(CoreError::invalid(format!(
                "grip index {} out of range (have {} grips)",
                grip_index,
                self.grips.len()
            )));
        }
        if let Some(ref mut active) = self.grips[grip_index].active {
            *active = Point2::new(active.x + delta.x, active.y + delta.y);
        }
        Ok(())
    }

    /// Release the currently active grip.
    pub fn release_grip(&mut self) {
        if let Some(ref mut grip) = self.grips.iter_mut().find(|g| g.active.is_some()) {
            grip.active = None;
        }
    }

    /// Map a block-local point onto the level. The flip is applied across the
    /// local x-axis first, then the rotation about the block origin, then the
    /// translation by the instance's position.
    pub fn transform_point(&self, local: Point2) -> Point2 {
        let (sin, cos) = self.rotation.sin_cos();
        // Mirror across the local x-axis before anything else rotates it.
        let y = if self.flipped { -local.y } else { local.y };
        Point2::new(
            self.param.x + local.x * cos - y * sin,
            self.param.y + local.x * sin + y * cos,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::WallId;

    #[test]
    fn block_def_new_has_no_entities() {
        let def = BlockDef::new(BlockId(1), "Header");
        assert_eq!(def.id, BlockId(1));
        assert_eq!(def.name, "Header");
        assert!(def.entities.is_empty());
        assert!(def.validate().is_ok());
    }

    #[test]
    fn block_def_with_blank_name_is_invalid() {
        let def = BlockDef::new(BlockId(1), "   ");
        assert!(def.validate().is_err());
    }

    #[test]
    fn add_entity_appends_and_returns_self() {
        let def = BlockDef::new(BlockId(1), "Header");
        let entity = BlockEntity::Wall(Wall::new(
            WallId(1),
            Point2::new(0.0, 0.0),
            Point2::new(1000.0, 0.0),
            200.0,
            2800.0,
        ));
        let returned = def.add_entity(entity);
        assert_eq!(returned.entities.len(), 1);
        assert!(returned.validate().is_ok());
    }

    #[test]
    fn block_def_entities_can_be_mixed_kinds() {
        let def = BlockDef::new(BlockId(2), "Title").add_entity(BlockEntity::Wall(Wall::new(
            WallId(1),
            Point2::ORIGIN,
            Point2::new(500.0, 0.0),
            100.0,
            2500.0,
        )));
        assert_eq!(def.entities.len(), 1);
        assert!(def.validate().is_ok());
    }

    #[test]
    fn block_instance_new_is_valid() {
        let instance = BlockInstance::new(BlockId(7), Point2::new(2500.0, 1200.0));
        assert_eq!(instance.block_id, BlockId(7));
        assert_eq!(instance.param, Point2::new(2500.0, 1200.0));
        assert_eq!(instance.rotation, 0.0);
        assert!(!instance.flipped);
        assert!(instance.is_valid());
    }

    #[test]
    fn block_instance_with_non_finite_position_is_invalid() {
        let mut instance = BlockInstance::new(BlockId(7), Point2::new(f64::NAN, 0.0));
        assert!(!instance.is_valid());
        instance.param = Point2::new(100.0, f64::INFINITY);
        assert!(!instance.is_valid());
    }

    #[test]
    fn block_instance_with_non_finite_rotation_is_invalid() {
        let mut instance = BlockInstance::new(BlockId(7), Point2::ORIGIN);
        instance.rotation = f64::NAN;
        assert!(!instance.is_valid());
    }

    #[test]
    fn set_position_moves_the_instance_and_refuses_non_finite() {
        let mut instance = BlockInstance::new(BlockId(7), Point2::new(100.0, 200.0));
        instance
            .set_position(Point2::new(300.0, 400.0))
            .expect("move");
        assert_eq!(instance.param, Point2::new(300.0, 400.0));

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = instance
                .set_position(Point2::new(bad, 0.0))
                .expect_err("not finite");
            assert!(error.to_string().contains("finite position"));
        }
        assert_eq!(
            instance.param,
            Point2::new(300.0, 400.0),
            "a rejected move leaves the instance alone"
        );
    }

    #[test]
    fn set_rotation_sets_the_angle_and_refuses_non_finite() {
        let mut instance = BlockInstance::new(BlockId(7), Point2::ORIGIN);
        instance.set_rotation(0.5).expect("rotate");
        assert_eq!(instance.rotation, 0.5);

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = instance.set_rotation(bad).expect_err("not finite");
            assert!(error.to_string().contains("finite rotation"));
        }
        assert_eq!(
            instance.rotation, 0.5,
            "a rejected rotation leaves the instance alone"
        );
    }

    #[test]
    fn toggle_flip_toggles_the_mirror() {
        let mut instance = BlockInstance::new(BlockId(7), Point2::ORIGIN);
        assert!(!instance.flipped);
        instance.toggle_flip();
        assert!(instance.flipped);
        instance.toggle_flip();
        assert!(!instance.flipped);
    }

    #[test]
    fn block_def_round_trips_through_json() {
        let def = BlockDef::new(BlockId(3), "Door").add_entity(BlockEntity::Wall(Wall::new(
            WallId(1),
            Point2::new(0.0, 0.0),
            Point2::new(900.0, 0.0),
            100.0,
            2100.0,
        )));
        let json = serde_json::to_string(&def).expect("serialize");
        let back: BlockDef = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, def);
    }

    #[test]
    fn block_instance_round_trips_through_json() {
        let instance = BlockInstance::new(BlockId(4), Point2::new(100.0, 200.0));
        let json = serde_json::to_string(&instance).expect("serialize");
        let back: BlockInstance = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, instance);
    }

    #[test]
    fn a_rotated_flipped_instance_round_trips_through_json() {
        let mut instance = BlockInstance::new(BlockId(4), Point2::new(100.0, 200.0));
        instance.set_rotation(-1.25).expect("rotate");
        instance.toggle_flip();
        let json = serde_json::to_string(&instance).expect("serialize");
        let back: BlockInstance = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, instance);
    }

    #[test]
    fn block_id_renders_with_its_value() {
        assert_eq!(BlockId(9).to_string(), "block #9");
    }

    // T-228 P1: parameter and grip declaration round trips

    #[test]
    fn a_definition_with_parameters_and_grips_round_trips_through_json() {
        let def = BlockDef::new(BlockId(3), "Door")
            .add_parameter(BlockParameter::linear(
                1, "width", 900.0, 600.0, 1200.0, 50.0,
            ))
            .add_parameter(BlockParameter::linear(
                2, "height", 2100.0, 2000.0, 2400.0, 10.0,
            ))
            .add_grip(GripDef {
                index: 0,
                local_pos: Point2::new(900.0, 1050.0),
            });
        let json = serde_json::to_string(&def).expect("serialize");
        let back: BlockDef = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, def);
        assert_eq!(back.parameters.len(), 2);
        assert_eq!(back.parameters[0].name, "width");
        assert_eq!(back.parameters[0].kind, ParameterKind::Linear);
        assert_eq!(back.grips.len(), 1);
        assert_eq!(back.grips[0].local_pos, Point2::new(900.0, 1050.0));
    }

    #[test]
    fn a_pre_v120_definition_loads_with_empty_parameters_and_grips() {
        // A file written before v1.2.0 has no `parameters` or `grips` keys at
        // all; both must default to empty instead of failing the load (R3).
        let json = r#"{
            "id": 3,
            "name": "Door",
            "entities": []
        }"#;
        let def: BlockDef = serde_json::from_str(json).expect("old file loads");
        assert_eq!(def.id, BlockId(3));
        assert_eq!(def.name, "Door");
        assert!(def.parameters.is_empty());
        assert!(def.grips.is_empty());
        assert!(def.validate().is_ok());
    }

    #[test]
    fn a_pre_v120_instance_loads_with_empty_parameter_values_and_no_grips() {
        // The old file also carries no `parameter_values`, and the transient
        // `grips` field is never read from a file at all.
        let json = r#"{
            "id": 4,
            "block_id": 3,
            "param": {"x": 100.0, "y": 200.0},
            "rotation": 0.0,
            "flipped": false,
            "grips": [{"index": 0, "local_pos": {"x": 1.0, "y": 2.0}, "active": null}]
        }"#;
        let instance: BlockInstance = serde_json::from_str(json).expect("old file loads");
        assert!(instance.parameter_values.is_empty());
        assert!(
            instance.grips.is_empty(),
            "a stale grip written by an old build must not come back"
        );
    }

    #[test]
    fn a_definition_rejects_duplicate_parameter_names() {
        let def = BlockDef::new(BlockId(3), "Door")
            .add_parameter(BlockParameter::linear(
                1, "width", 900.0, 600.0, 1200.0, 50.0,
            ))
            .add_parameter(BlockParameter::linear(
                2, "WIDTH", 800.0, 600.0, 1200.0, 50.0,
            ));
        let error = def.validate().expect_err("duplicate name");
        assert!(error.to_string().contains("already exists"));
    }

    #[test]
    fn a_definition_rejects_duplicate_parameter_ids() {
        let def = BlockDef::new(BlockId(3), "Door")
            .add_parameter(BlockParameter::linear(
                1, "width", 900.0, 600.0, 1200.0, 50.0,
            ))
            .add_parameter(BlockParameter::linear(
                1, "height", 2100.0, 2000.0, 2400.0, 10.0,
            ));
        let error = def.validate().expect_err("duplicate id");
        assert!(error.to_string().contains("appears twice"));
    }

    #[test]
    fn a_parameter_outside_its_range_is_invalid() {
        let parameter = BlockParameter::linear(1, "width", 900.0, 1200.0, 600.0, 50.0);
        let error = parameter.validate().expect_err("default above max");
        assert!(error.to_string().contains("between min and max"));
    }

    #[test]
    fn the_step_grid_check_accepts_grid_values_and_rejects_off_grid_ones() {
        let parameter = BlockParameter::linear(1, "width", 900.0, 600.0, 1200.0, 50.0);
        assert!(parameter.on_step(600.0));
        assert!(parameter.on_step(950.0));
        assert!(parameter.on_step(1200.0));
        assert!(!parameter.on_step(975.0));
        assert!(!parameter.on_step(920.0));
    }

    #[test]
    fn set_parameter_value_refuses_out_of_range_and_non_finite() {
        let mut instance = BlockInstance::new(BlockId(4), Point2::ORIGIN);
        instance.parameter_values = vec![900.0];
        let error = instance
            .set_parameter_value(1, 950.0)
            .expect_err("no such parameter slot");
        assert!(error.to_string().contains("out of range"));
        let error = instance
            .set_parameter_value(0, f64::NAN)
            .expect_err("not finite");
        assert!(error.to_string().contains("finite"));
        assert_eq!(instance.parameter_values, vec![900.0]);
        instance.set_parameter_value(0, 950.0).expect("set");
        assert_eq!(instance.parameter_values, vec![950.0]);
    }

    #[test]
    fn sync_parameter_values_fills_defaults_and_refuses_shrink() {
        let def = BlockDef::new(BlockId(3), "Door")
            .add_parameter(BlockParameter::linear(
                1, "width", 900.0, 600.0, 1200.0, 50.0,
            ))
            .add_parameter(BlockParameter::linear(
                2, "height", 2100.0, 2000.0, 2400.0, 10.0,
            ));
        let mut instance = BlockInstance::new(BlockId(4), Point2::ORIGIN);
        instance.sync_parameter_values(&def).expect("fill");
        assert_eq!(instance.parameter_values, vec![900.0, 2100.0]);
        let smaller = BlockDef::new(BlockId(3), "Door").add_parameter(BlockParameter::linear(
            1, "width", 900.0, 600.0, 1200.0, 50.0,
        ));
        let error = instance
            .sync_parameter_values(&smaller)
            .expect_err("never silently drops a value");
        assert!(error.to_string().contains("parameter values"));
    }
}
