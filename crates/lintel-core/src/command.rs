//! Every edit the user can make is a `Command`.
//!
//! The UI never mutates the model directly: it sends a command and renders the
//! result (addendum K.3). That is what makes the workflow tests in
//! `tests/workflows.rs` exercise the *same* path the app uses.

use serde::{Deserialize, Serialize};

use crate::block::{BlockDef, BlockId, BlockInstance, BlockParameter};
use crate::constraint::Constraint;
use crate::construction::{ConstructionEntity, ConstructionKind};
use crate::dimension::{Dimension, DimensionAnchor, DimensionKind, MAX_LABEL_PRECISION};
use crate::error::CoreError;
use crate::geom::{Bounds, Point2};
use crate::ids::{
    ConstructionId, DimensionId, LabelId, LayerGroupId, LayerId, LevelId, OpeningId, WallId,
};
use crate::label::{PlanLabel, MAX_LABEL_HEIGHT_MM, MIN_LABEL_HEIGHT_MM};
use crate::layer::{
    EntitySelector, Layer, LayerProperty, Linetype, Rgb, MAX_LAYER_NAME_CHARS, MAX_LINEWEIGHT_MM,
    MIN_LINEWEIGHT_MM,
};
use crate::level::Level;
use crate::opening::{
    Opening, OpeningKind, MAX_OPENING_HEIGHT, MAX_OPENING_WIDTH, MIN_OPENING_HEIGHT,
    MIN_OPENING_WIDTH,
};
use crate::project::Project;
use crate::title_block::TitleBlock;
use crate::units::UnitSystem;
use crate::viewport::{Viewport, MAX_CAPTION_CHARS};
use crate::wall::{
    Wall, MAX_WALL_HEIGHT, MAX_WALL_THICKNESS, MIN_WALL_HEIGHT, MIN_WALL_LENGTH, MIN_WALL_THICKNESS,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    AddWall {
        start: Point2,
        end: Point2,
        thickness: f64,
        height: f64,
    },
    MoveWall {
        id: WallId,
        start: Point2,
        end: Point2,
    },
    SetWallThickness {
        id: WallId,
        thickness: f64,
    },
    SetWallHeight {
        id: WallId,
        height: f64,
    },
    DeleteWall {
        id: WallId,
    },
    PlaceOpening {
        kind: OpeningKind,
        host: WallId,
        offset: f64,
    },
    MoveOpening {
        id: OpeningId,
        offset: f64,
    },
    SetOpeningKind {
        id: OpeningId,
        kind: OpeningKind,
    },
    SetOpeningSize {
        id: OpeningId,
        width: f64,
        height: f64,
        sill: f64,
    },
    FlipOpening {
        id: OpeningId,
    },
    DeleteOpening {
        id: OpeningId,
    },
    PlaceDimension {
        kind: DimensionKind,
        start: Point2,
        end: Point2,
        offset: f64,
    },
    MoveDimension {
        id: DimensionId,
        start: Point2,
        end: Point2,
    },
    SetDimensionOffset {
        id: DimensionId,
        offset: f64,
    },
    SetDimensionKind {
        id: DimensionId,
        kind: DimensionKind,
    },
    SetDimensionExtensionLines {
        id: DimensionId,
        extension_lines: bool,
    },
    SetDimensionStartAnchor {
        id: DimensionId,
        anchor: Option<DimensionAnchor>,
    },
    SetDimensionEndAnchor {
        id: DimensionId,
        anchor: Option<DimensionAnchor>,
    },
    SetDimensionWitnessGap {
        id: DimensionId,
        gap: f64,
    },
    SetDimensionWitnessOverrun {
        id: DimensionId,
        overrun: f64,
    },
    SetDimensionPrecision {
        id: DimensionId,
        precision: u8,
    },
    DeleteDimension {
        id: DimensionId,
    },
    SetDimensionAnnotative {
        id: DimensionId,
        annotative: bool,
    },
    SetDimensionAnnotativeScale {
        id: DimensionId,
        scale: f64,
    },
    CreateBaselineDimension {
        base_id: DimensionId,
        point: Point2,
    },
    CreateContinuedDimension {
        base_id: DimensionId,
        point: Point2,
    },
    PlaceLabel {
        anchor: Point2,
        text: String,
    },
    SetLabelText {
        id: LabelId,
        text: String,
    },
    MoveLabel {
        id: LabelId,
        anchor: Point2,
    },
    DeleteLabel {
        id: LabelId,
    },
    CreateLayer {
        name: String,
        color: Option<Rgb>,
        linetype: Linetype,
        lineweight_mm: f64,
    },
    DeleteLayer {
        layer_id: LayerId,
    },
    SetLayerProperty {
        layer_id: LayerId,
        property: LayerProperty,
    },
    AssignEntityToLayer {
        entity: EntitySelector,
        layer_id: LayerId,
    },
    CreateLayerGroup {
        name: String,
        parent: Option<LayerGroupId>,
    },
    DeleteLayerGroup {
        group_id: LayerGroupId,
        reassign_children: bool,
    },
    RenameLayerGroup {
        group_id: LayerGroupId,
        name: String,
    },
    AssignLayerToGroup {
        layer_id: LayerId,
        group_id: Option<LayerGroupId>,
    },
    SetLayerGroupCollapsed {
        group_id: LayerGroupId,
        collapsed: bool,
    },
    SaveLayerState {
        name: String,
    },
    RestoreLayerState {
        name: String,
    },
    DeleteLayerState {
        name: String,
    },
    CreateConstruction {
        kind: ConstructionKind,
    },
    DeleteConstruction {
        id: ConstructionId,
    },
    SetConstructionVisible {
        id: ConstructionId,
        visible: bool,
    },
    AddLevel {
        name: String,
        elevation: f64,
    },
    DeleteLevel {
        id: LevelId,
    },
    SetActiveLevel {
        id: LevelId,
    },
    SetUnits {
        units: UnitSystem,
    },
    RenameProject {
        name: String,
    },
    AddConstraint {
        constraint: Constraint,
    },
    RemoveConstraint {
        index: usize,
    },
    SetTitleBlock {
        title_block: TitleBlock,
    },
    AddViewport {
        level: LevelId,
        region: Bounds,
        scale_denominator: u32,
        caption: String,
    },
    RemoveViewport {
        index: usize,
    },
    AddBlockDef {
        block: BlockDef,
    },
    RemoveBlockDef {
        block_id: BlockId,
    },
    AddBlockInstance {
        block_id: BlockId,
        position: Point2,
    },
    RemoveBlockInstance {
        block_id: BlockId,
    },
    DeleteBlockInstance {
        block_instance_id: BlockId,
    },
    MoveBlockInstance {
        block_instance_id: BlockId,
        position: Point2,
    },
    RotateBlockInstance {
        block_instance_id: BlockId,
        rotation: f64,
    },
    FlipBlockInstance {
        block_instance_id: BlockId,
    },
    GripBlockInstance {
        block_instance_id: BlockId,
        grip_index: usize,
    },
    MoveBlockInstanceGrip {
        block_instance_id: BlockId,
        grip_index: usize,
        delta: Point2,
    },
    ReleaseBlockInstanceGrip {
        block_instance_id: BlockId,
    },
    AddBlockParameter {
        block_id: BlockId,
        parameter: BlockParameter,
    },
    RemoveBlockParameter {
        block_id: BlockId,
        parameter_id: u32,
    },
    SetInstanceParameter {
        block_instance_id: BlockId,
        parameter_id: u32,
        value: f64,
    },
}

/// What a successful command created, so the UI can select it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Applied {
    pub wall: Option<WallId>,
    pub opening: Option<OpeningId>,
    pub dimension: Option<DimensionId>,
    pub label: Option<LabelId>,
    pub level: Option<LevelId>,
    pub layer: Option<LayerId>,
    pub construction: Option<ConstructionId>,
    pub block_instance: Option<BlockId>,
}

pub(crate) fn apply_command(project: &mut Project, command: Command) -> Result<Applied, CoreError> {
    match command {
        Command::AddWall {
            start,
            end,
            thickness,
            height,
        } => add_wall(project, start, end, thickness, height),
        Command::MoveWall { id, start, end } => move_wall(project, id, start, end),
        Command::SetWallThickness { id, thickness } => {
            validate_thickness(thickness)?;
            wall_mut(project, id)?.thickness = thickness;
            Ok(Applied::default())
        }
        Command::SetWallHeight { id, height } => {
            validate_height(height)?;
            wall_mut(project, id)?.height = height;
            Ok(Applied::default())
        }
        Command::DeleteWall { id } => delete_wall(project, id),
        Command::PlaceOpening { kind, host, offset } => place_opening(project, kind, host, offset),
        Command::MoveOpening { id, offset } => move_opening(project, id, offset),
        Command::SetOpeningSize {
            id,
            width,
            height,
            sill,
        } => set_opening_size(project, id, width, height, sill),
        Command::SetOpeningKind { id, kind } => {
            let level = active_level_mut(project)?;
            let opening = level
                .opening_mut(id)
                .ok_or(CoreError::OpeningNotFound(id))?;
            opening.kind = kind;
            Ok(Applied::default())
        }
        Command::FlipOpening { id } => {
            let level = active_level_mut(project)?;
            let opening = level
                .opening_mut(id)
                .ok_or(CoreError::OpeningNotFound(id))?;
            opening.flipped = !opening.flipped;
            Ok(Applied::default())
        }
        Command::DeleteOpening { id } => {
            let level = active_level_mut(project)?;
            let before = level.openings.len();
            level.openings.retain(|o| o.id != id);
            if level.openings.len() == before {
                return Err(CoreError::OpeningNotFound(id));
            }
            Ok(Applied::default())
        }
        Command::PlaceDimension {
            kind,
            start,
            end,
            offset,
        } => place_dimension(project, kind, start, end, offset),
        Command::MoveDimension { id, start, end } => move_dimension(project, id, start, end),
        Command::SetDimensionOffset { id, offset } => {
            validate_dimension_offset(offset)?;
            let level = active_level_mut(project)?;
            let dimension = level
                .dimension_mut(id)
                .ok_or(CoreError::DimensionNotFound(id))?;
            dimension.offset = offset;
            Ok(Applied::default())
        }
        Command::SetDimensionKind { id, kind } => {
            let level = active_level_mut(project)?;
            let dimension = level
                .dimension_mut(id)
                .ok_or(CoreError::DimensionNotFound(id))?;
            let mut candidate = dimension.clone();
            candidate.kind = kind;
            validate_dimension(&candidate)?;
            dimension.kind = kind;
            Ok(Applied::default())
        }
        Command::SetDimensionExtensionLines {
            id,
            extension_lines,
        } => {
            let level = active_level_mut(project)?;
            let dimension = level
                .dimension_mut(id)
                .ok_or(CoreError::DimensionNotFound(id))?;
            dimension.extension_lines = extension_lines;
            Ok(Applied::default())
        }
        Command::SetDimensionStartAnchor { id, anchor } => {
            validate_anchor(anchor.as_ref())?;
            dimension_mut(project, id)?.start_anchor = anchor;
            Ok(Applied::default())
        }
        Command::SetDimensionEndAnchor { id, anchor } => {
            validate_anchor(anchor.as_ref())?;
            dimension_mut(project, id)?.end_anchor = anchor;
            Ok(Applied::default())
        }
        Command::SetDimensionWitnessGap { id, gap } => {
            validate_witness_margin(gap, "gap")?;
            dimension_mut(project, id)?.witness_gap = gap;
            Ok(Applied::default())
        }
        Command::SetDimensionWitnessOverrun { id, overrun } => {
            validate_witness_margin(overrun, "overrun")?;
            dimension_mut(project, id)?.witness_overrun = overrun;
            Ok(Applied::default())
        }
        Command::SetDimensionPrecision { id, precision } => {
            validate_label_precision(precision)?;
            dimension_mut(project, id)?.label_precision = precision;
            Ok(Applied::default())
        }
        Command::SetDimensionAnnotative { id, annotative } => {
            set_dimension_annotative(project, id, annotative)
        }
        Command::SetDimensionAnnotativeScale { id, scale } => {
            set_dimension_annotative_scale(project, id, scale)
        }
        Command::CreateBaselineDimension { base_id, point } => {
            create_baseline_dimension(project, base_id, point)
        }
        Command::CreateContinuedDimension { base_id, point } => {
            create_continued_dimension(project, base_id, point)
        }
        Command::DeleteDimension { id } => {
            let level = active_level_mut(project)?;
            let before = level.dimensions.len();
            level.dimensions.retain(|d| d.id != id);
            if level.dimensions.len() == before {
                return Err(CoreError::DimensionNotFound(id));
            }
            Ok(Applied::default())
        }
        Command::PlaceLabel { anchor, text } => place_label(project, anchor, text),
        Command::SetLabelText { id, text } => {
            let level = active_level(project)?;
            let existing = level.label(id).ok_or(CoreError::LabelNotFound(id))?;
            let mut candidate = existing.clone();
            candidate.text = text.trim().to_string();
            validate_label(&candidate)?;
            let level = active_level_mut(project)?;
            let label = level.label_mut(id).ok_or(CoreError::LabelNotFound(id))?;
            label.text = candidate.text;
            Ok(Applied::default())
        }
        Command::MoveLabel { id, anchor } => {
            let level = active_level(project)?;
            let existing = level.label(id).ok_or(CoreError::LabelNotFound(id))?;
            let mut candidate = existing.clone();
            candidate.anchor = anchor;
            validate_label(&candidate)?;
            let level = active_level_mut(project)?;
            let label = level.label_mut(id).ok_or(CoreError::LabelNotFound(id))?;
            label.anchor = anchor;
            Ok(Applied::default())
        }
        Command::DeleteLabel { id } => {
            let level = active_level_mut(project)?;
            let before = level.labels.len();
            level.labels.retain(|l| l.id != id);
            if level.labels.len() == before {
                return Err(CoreError::LabelNotFound(id));
            }
            Ok(Applied::default())
        }
        Command::CreateLayer {
            name,
            color,
            linetype,
            lineweight_mm,
        } => create_layer(project, name, color, linetype, lineweight_mm),
        Command::DeleteLayer { layer_id } => delete_layer(project, layer_id),
        Command::SetLayerProperty { layer_id, property } => {
            set_layer_property(project, layer_id, property)
        }
        Command::AssignEntityToLayer { entity, layer_id } => {
            assign_entity_to_layer(project, entity, layer_id)
        }
        Command::CreateLayerGroup { name, parent } => create_layer_group(project, name, parent),
        Command::DeleteLayerGroup {
            group_id,
            reassign_children,
        } => delete_layer_group(project, group_id, reassign_children),
        Command::RenameLayerGroup { group_id, name } => rename_layer_group(project, group_id, name),
        Command::AssignLayerToGroup { layer_id, group_id } => {
            assign_layer_to_group(project, layer_id, group_id)
        }
        Command::SetLayerGroupCollapsed {
            group_id,
            collapsed,
        } => set_layer_group_collapsed(project, group_id, collapsed),
        Command::SaveLayerState { name } => save_layer_state(project, name),
        Command::RestoreLayerState { name } => restore_layer_state(project, name),
        Command::DeleteLayerState { name } => delete_layer_state(project, name),
        Command::GripBlockInstance {
            block_instance_id,
            grip_index,
        } => grip_block_instance(project, block_instance_id, grip_index),
        Command::MoveBlockInstanceGrip {
            block_instance_id,
            grip_index,
            delta,
        } => move_block_instance_grip(project, block_instance_id, grip_index, delta),
        Command::ReleaseBlockInstanceGrip { block_instance_id } => {
            release_block_instance_grip(project, block_instance_id)
        }
        Command::AddBlockParameter {
            block_id,
            parameter,
        } => add_block_parameter(project, block_id, parameter),
        Command::RemoveBlockParameter {
            block_id,
            parameter_id,
        } => remove_block_parameter(project, block_id, parameter_id),
        Command::SetInstanceParameter {
            block_instance_id,
            parameter_id,
            value,
        } => set_instance_parameter(project, block_instance_id, parameter_id, value),
        Command::CreateConstruction { kind } => create_construction(project, kind),
        Command::DeleteConstruction { id } => delete_construction(project, id),
        Command::SetConstructionVisible { id, visible } => {
            let level = active_level_mut(project)?;
            let entity = level
                .construction_mut(id)
                .ok_or(CoreError::ConstructionNotFound(id))?;
            entity.visible = visible;
            Ok(Applied::default())
        }
        Command::AddLevel { name, elevation } => add_level(project, name, elevation),
        Command::DeleteLevel { id } => delete_level(project, id),
        Command::SetActiveLevel { id } => {
            if project.level(id).is_none() {
                return Err(CoreError::LevelNotFound(id));
            }
            project.active_level = id;
            Ok(Applied::default())
        }
        Command::SetUnits { units } => {
            project.units = units;
            Ok(Applied::default())
        }
        Command::RenameProject { name } => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return Err(CoreError::invalid("a project needs a name"));
            }
            project.name = trimmed.to_string();
            Ok(Applied::default())
        }
        Command::AddConstraint { constraint } => add_constraint(project, constraint),
        Command::RemoveConstraint { index } => remove_constraint(project, index),
        Command::SetTitleBlock { title_block } => set_title_block(project, title_block),
        Command::AddViewport {
            level,
            region,
            scale_denominator,
            caption,
        } => add_viewport(project, level, region, scale_denominator, caption),
        Command::RemoveViewport { index } => remove_viewport(project, index),
        Command::AddBlockDef { block } => add_block_def(project, block),
        Command::RemoveBlockDef { block_id } => remove_block_def(project, block_id),
        Command::AddBlockInstance { block_id, position } => {
            add_block_instance(project, block_id, position)
        }
        Command::RemoveBlockInstance { block_id } => remove_block_instance(project, block_id),
        Command::DeleteBlockInstance { block_instance_id } => {
            delete_block_instance(project, block_instance_id)
        }
        Command::MoveBlockInstance {
            block_instance_id,
            position,
        } => move_block_instance(project, block_instance_id, position),
        Command::RotateBlockInstance {
            block_instance_id,
            rotation,
        } => rotate_block_instance(project, block_instance_id, rotation),
        Command::FlipBlockInstance { block_instance_id } => {
            flip_block_instance(project, block_instance_id)
        }
    }
}

pub(crate) fn active_level_mut(project: &mut Project) -> Result<&mut Level, CoreError> {
    let active = project.active_level;
    project
        .level_mut(active)
        .ok_or(CoreError::LevelNotFound(active))
}

fn active_level(project: &Project) -> Result<&Level, CoreError> {
    let active = project.active_level;
    project
        .level(active)
        .ok_or(CoreError::LevelNotFound(active))
}

fn wall_mut(project: &mut Project, id: WallId) -> Result<&mut Wall, CoreError> {
    active_level_mut(project)?
        .wall_mut(id)
        .ok_or(CoreError::WallNotFound(id))
}

fn dimension_mut(project: &mut Project, id: DimensionId) -> Result<&mut Dimension, CoreError> {
    active_level_mut(project)?
        .dimension_mut(id)
        .ok_or(CoreError::DimensionNotFound(id))
}

fn validate_thickness(thickness: f64) -> Result<(), CoreError> {
    if thickness.is_finite() && (MIN_WALL_THICKNESS..=MAX_WALL_THICKNESS).contains(&thickness) {
        Ok(())
    } else {
        Err(CoreError::invalid(format!(
            "a wall thickness must be between {MIN_WALL_THICKNESS} mm and {MAX_WALL_THICKNESS} mm"
        )))
    }
}

fn validate_height(height: f64) -> Result<(), CoreError> {
    if height.is_finite() && (MIN_WALL_HEIGHT..=MAX_WALL_HEIGHT).contains(&height) {
        Ok(())
    } else {
        Err(CoreError::invalid(format!(
            "a wall height must be between {MIN_WALL_HEIGHT} mm and {MAX_WALL_HEIGHT} mm"
        )))
    }
}

fn add_wall(
    project: &mut Project,
    start: Point2,
    end: Point2,
    thickness: f64,
    height: f64,
) -> Result<Applied, CoreError> {
    if !start.is_finite() || !end.is_finite() {
        return Err(CoreError::invalid("a wall needs two finite points"));
    }
    if start.distance(end) < MIN_WALL_LENGTH {
        return Err(CoreError::invalid(format!(
            "a wall needs a length of at least {MIN_WALL_LENGTH} mm"
        )));
    }
    validate_thickness(thickness)?;
    validate_height(height)?;
    let id = WallId(project.allocate_id());
    let wall = Wall::new(id, start, end, thickness, height);
    active_level_mut(project)?.walls.push(wall);
    Ok(Applied {
        wall: Some(id),
        ..Applied::default()
    })
}

fn move_wall(
    project: &mut Project,
    id: WallId,
    start: Point2,
    end: Point2,
) -> Result<Applied, CoreError> {
    if !start.is_finite() || !end.is_finite() {
        return Err(CoreError::invalid("a wall needs two finite points"));
    }
    if start.distance(end) < MIN_WALL_LENGTH {
        return Err(CoreError::invalid(format!(
            "a wall needs a length of at least {MIN_WALL_LENGTH} mm"
        )));
    }
    let level = active_level(project)?;
    let existing = level.wall(id).ok_or(CoreError::WallNotFound(id))?;
    let candidate = Wall::new(id, start, end, existing.thickness, existing.height);
    for opening in level.openings_on(id) {
        if !opening.fits_on(&candidate) {
            return Err(CoreError::invalid(format!(
                "{} would no longer fit on {}",
                opening.id, id
            )));
        }
    }
    let level = active_level_mut(project)?;
    let wall = level.wall_mut(id).ok_or(CoreError::WallNotFound(id))?;
    wall.start = start;
    wall.end = end;
    // Auto-solve constraints after wall moves
    let constraints = level.constraints.clone();
    let _moved = crate::constraint::apply_constraints_to_anchors(level, &constraints);
    Ok(Applied::default())
}

fn delete_wall(project: &mut Project, id: WallId) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    let before = level.walls.len();
    level.walls.retain(|w| w.id != id);
    if level.walls.len() == before {
        return Err(CoreError::WallNotFound(id));
    }
    // A hosted opening cannot outlive its wall.
    level.openings.retain(|o| o.host != id);
    // Cascade delete constraints referencing this wall
    let constraints_before = level.constraints.len();
    level.constraints.retain(
        |c| !matches!(c, Constraint::PerpendicularDistance { wall_id, .. } if *wall_id == id),
    );
    // Clear anchors on dimensions that referenced this wall
    for dimension in &mut level.dimensions {
        if let Some(ref mut anchor) = dimension.start_anchor {
            if anchor.wall_id() == Some(id) {
                *anchor = DimensionAnchor::Free;
            }
        }
        if let Some(ref mut anchor) = dimension.end_anchor {
            if anchor.wall_id() == Some(id) {
                *anchor = DimensionAnchor::Free;
            }
        }
    }
    let _constraints_removed = constraints_before - level.constraints.len();
    Ok(Applied::default())
}

fn validate_dimension_offset(offset: f64) -> Result<(), CoreError> {
    if offset.is_finite() && offset > 0.0 {
        Ok(())
    } else {
        Err(CoreError::invalid(
            "a dimension offset must be a distance greater than zero",
        ))
    }
}

fn validate_anchor(anchor: Option<&DimensionAnchor>) -> Result<(), CoreError> {
    if anchor.is_some_and(|anchor| !anchor.is_valid()) {
        return Err(CoreError::invalid(
            "a dimension anchor must sit between the ends of its wall",
        ));
    }
    Ok(())
}

fn validate_witness_margin(margin: f64, what: &str) -> Result<(), CoreError> {
    if margin.is_finite() && margin >= 0.0 {
        Ok(())
    } else {
        Err(CoreError::invalid(format!(
            "a witness-line {what} must be a distance of zero or more"
        )))
    }
}

fn validate_label_precision(precision: u8) -> Result<(), CoreError> {
    if precision <= MAX_LABEL_PRECISION {
        Ok(())
    } else {
        Err(CoreError::invalid(format!(
            "a dimension label shows at most {MAX_LABEL_PRECISION} decimal places"
        )))
    }
}

fn validate_dimension(dimension: &Dimension) -> Result<(), CoreError> {
    if !dimension.start.is_finite() || !dimension.end.is_finite() {
        return Err(CoreError::invalid("a dimension needs two finite points"));
    }
    let length = dimension.length();
    if !length.is_finite() || length <= 0.0 {
        return Err(CoreError::invalid(
            "a dimension needs two different measured points",
        ));
    }
    validate_dimension_offset(dimension.offset)
}

fn place_dimension(
    project: &mut Project,
    kind: DimensionKind,
    start: Point2,
    end: Point2,
    offset: f64,
) -> Result<Applied, CoreError> {
    // Validate before allocating so a rejected command does not burn an id.
    let candidate = Dimension::new(DimensionId(0), kind, start, end, offset);
    validate_dimension(&candidate)?;
    let id = DimensionId(project.allocate_id());
    let dimension = Dimension::new(id, kind, start, end, offset);
    active_level_mut(project)?.dimensions.push(dimension);
    Ok(Applied {
        dimension: Some(id),
        ..Applied::default()
    })
}

fn move_dimension(
    project: &mut Project,
    id: DimensionId,
    start: Point2,
    end: Point2,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let existing = level
        .dimension(id)
        .ok_or(CoreError::DimensionNotFound(id))?;
    let mut candidate = existing.clone();
    candidate.start = start;
    candidate.end = end;
    validate_dimension(&candidate)?;
    let level = active_level_mut(project)?;
    let dimension = level
        .dimension_mut(id)
        .ok_or(CoreError::DimensionNotFound(id))?;
    dimension.start = start;
    dimension.end = end;
    Ok(Applied::default())
}

fn validate_label(label: &PlanLabel) -> Result<(), CoreError> {
    if !label.anchor.is_finite() {
        return Err(CoreError::invalid("a label needs a finite position"));
    }
    if label.text.trim().is_empty() {
        return Err(CoreError::invalid("a label needs some text"));
    }
    if !label.height_mm.is_finite()
        || !(MIN_LABEL_HEIGHT_MM..=MAX_LABEL_HEIGHT_MM).contains(&label.height_mm)
    {
        return Err(CoreError::invalid(format!(
            "a label height must be between {MIN_LABEL_HEIGHT_MM} mm and {MAX_LABEL_HEIGHT_MM} mm"
        )));
    }
    Ok(())
}

fn place_label(project: &mut Project, anchor: Point2, text: String) -> Result<Applied, CoreError> {
    // Validate before allocating so a rejected command does not burn an id.
    let text = text.trim().to_string();
    let candidate = PlanLabel::new(LabelId(0), anchor, text.clone());
    validate_label(&candidate)?;
    let id = LabelId(project.allocate_id());
    let label = PlanLabel::new(id, anchor, text);
    active_level_mut(project)?.labels.push(label);
    Ok(Applied {
        label: Some(id),
        ..Applied::default()
    })
}

fn set_dimension_annotative(
    project: &mut Project,
    id: DimensionId,
    annotative: bool,
) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    let dimension = level
        .dimension_mut(id)
        .ok_or(CoreError::DimensionNotFound(id))?;
    dimension.annotative = annotative;
    Ok(Applied {
        dimension: Some(id),
        ..Applied::default()
    })
}

fn set_dimension_annotative_scale(
    project: &mut Project,
    id: DimensionId,
    scale: f64,
) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    let dimension = level
        .dimension_mut(id)
        .ok_or(CoreError::DimensionNotFound(id))?;
    dimension.annotative_scale = scale;
    Ok(Applied {
        dimension: Some(id),
        ..Applied::default()
    })
}

fn create_baseline_dimension(
    project: &mut Project,
    base_id: DimensionId,
    point: Point2,
) -> Result<Applied, CoreError> {
    let base_id_u64 = base_id.0;
    let new_id = project.allocate_id();
    let level = active_level_mut(project)?;
    let base = level
        .dimension(DimensionId(base_id_u64))
        .ok_or(CoreError::DimensionNotFound(DimensionId(base_id_u64)))?;
    // Create a new baseline dimension starting from the base dimension's end point
    let new_dim = Dimension::new(DimensionId(new_id), base.kind, base.end, point, base.offset);
    let dim_with_updates = Dimension {
        style: base.style.clone(),
        annotative: base.annotative,
        annotative_scale: base.annotative_scale,
        label_precision: base.label_precision,
        ..new_dim
    };
    level.dimensions.push(dim_with_updates);
    Ok(Applied {
        dimension: Some(DimensionId(new_id)),
        ..Applied::default()
    })
}

fn create_continued_dimension(
    project: &mut Project,
    base_id: DimensionId,
    point: Point2,
) -> Result<Applied, CoreError> {
    let base_id_u64 = base_id.0;
    let new_id = project.allocate_id();
    let level = active_level_mut(project)?;
    let base = level
        .dimension(DimensionId(base_id_u64))
        .ok_or(CoreError::DimensionNotFound(DimensionId(base_id_u64)))?;
    // Create a continued dimension sharing the same anchor points as the base
    let new_dim = Dimension::new(
        DimensionId(new_id),
        base.kind,
        base.start,
        point,
        base.offset,
    );
    let dim_with_updates = Dimension {
        style: base.style.clone(),
        annotative: base.annotative,
        annotative_scale: base.annotative_scale,
        label_precision: base.label_precision,
        ..new_dim
    };
    level.dimensions.push(dim_with_updates);
    Ok(Applied {
        dimension: Some(DimensionId(new_id)),
        ..Applied::default()
    })
}

fn place_opening(
    project: &mut Project,
    kind: OpeningKind,
    host: WallId,
    offset: f64,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let wall = level.wall(host).ok_or(CoreError::WallNotFound(host))?;
    let id = OpeningId(project.next_id);
    let candidate = Opening::new(id, kind, host, offset);
    if !candidate.fits_on(wall) {
        return Err(CoreError::invalid(format!(
            "a {} mm {} does not fit on {}",
            candidate.width.round(),
            kind.label().to_ascii_lowercase(),
            host
        )));
    }
    if let Some(clash) = overlap_on(
        level,
        host,
        None,
        candidate.start_offset(),
        candidate.end_offset(),
    ) {
        return Err(CoreError::invalid(format!(
            "the new {} would overlap {}",
            kind.label().to_ascii_lowercase(),
            clash
        )));
    }
    let id = OpeningId(project.allocate_id());
    let opening = Opening::new(id, kind, host, offset);
    active_level_mut(project)?.openings.push(opening);
    Ok(Applied {
        opening: Some(id),
        ..Applied::default()
    })
}

fn move_opening(project: &mut Project, id: OpeningId, offset: f64) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let existing = level.opening(id).ok_or(CoreError::OpeningNotFound(id))?;
    let host = level
        .wall(existing.host)
        .ok_or(CoreError::WallNotFound(existing.host))?;
    let mut candidate = existing.clone();
    candidate.offset = offset;
    if !candidate.fits_on(host) {
        return Err(CoreError::invalid(format!(
            "{} would no longer fit on {}",
            id, existing.host
        )));
    }
    if let Some(clash) = overlap_on(
        level,
        existing.host,
        Some(id),
        candidate.start_offset(),
        candidate.end_offset(),
    ) {
        return Err(CoreError::invalid(format!("{id} would overlap {clash}")));
    }
    let level = active_level_mut(project)?;
    level
        .opening_mut(id)
        .ok_or(CoreError::OpeningNotFound(id))?
        .offset = offset;
    Ok(Applied::default())
}

fn set_opening_size(
    project: &mut Project,
    id: OpeningId,
    width: f64,
    height: f64,
    sill: f64,
) -> Result<Applied, CoreError> {
    if !width.is_finite() || !(MIN_OPENING_WIDTH..=MAX_OPENING_WIDTH).contains(&width) {
        return Err(CoreError::invalid(format!(
            "an opening width must be between {MIN_OPENING_WIDTH} mm and {MAX_OPENING_WIDTH} mm"
        )));
    }
    if !height.is_finite() || !(MIN_OPENING_HEIGHT..=MAX_OPENING_HEIGHT).contains(&height) {
        return Err(CoreError::invalid(format!(
            "an opening height must be between {MIN_OPENING_HEIGHT} mm and {MAX_OPENING_HEIGHT} mm"
        )));
    }
    if !sill.is_finite() || sill < 0.0 {
        return Err(CoreError::invalid("a sill cannot be below the floor"));
    }

    let level = active_level(project)?;
    let existing = level.opening(id).ok_or(CoreError::OpeningNotFound(id))?;
    let host = level
        .wall(existing.host)
        .ok_or(CoreError::WallNotFound(existing.host))?;
    let mut candidate = existing.clone();
    candidate.width = width;
    candidate.height = height;
    candidate.sill = sill;
    if !candidate.fits_on(host) {
        return Err(CoreError::invalid(format!(
            "{id} would no longer fit on {} at {width} mm wide",
            existing.host
        )));
    }
    if let Some(clash) = overlap_on(
        level,
        existing.host,
        Some(id),
        candidate.start_offset(),
        candidate.end_offset(),
    ) {
        return Err(CoreError::invalid(format!("{id} would overlap {clash}")));
    }
    let level = active_level_mut(project)?;
    let opening = level
        .opening_mut(id)
        .ok_or(CoreError::OpeningNotFound(id))?;
    opening.width = width;
    opening.height = height;
    opening.sill = sill;
    Ok(Applied::default())
}

fn overlap_on(
    level: &Level,
    host: WallId,
    exclude: Option<OpeningId>,
    start: f64,
    end: f64,
) -> Option<OpeningId> {
    level
        .openings_on(host)
        .filter(|o| Some(o.id) != exclude)
        .find(|o| start < o.end_offset() && end > o.start_offset())
        .map(|o| o.id)
}

fn validate_layer_name(name: &str) -> Result<(), CoreError> {
    if name.is_empty() {
        return Err(CoreError::invalid("a layer needs a name"));
    }
    if name.chars().count() > MAX_LAYER_NAME_CHARS {
        return Err(CoreError::invalid(format!(
            "a layer name must be at most {MAX_LAYER_NAME_CHARS} characters"
        )));
    }
    Ok(())
}

fn validate_lineweight(weight: f64) -> Result<(), CoreError> {
    if weight.is_finite() && (MIN_LINEWEIGHT_MM..=MAX_LINEWEIGHT_MM).contains(&weight) {
        Ok(())
    } else {
        Err(CoreError::invalid(format!(
            "a lineweight must be between {MIN_LINEWEIGHT_MM} mm and {MAX_LINEWEIGHT_MM} mm"
        )))
    }
}

fn validate_linetype(linetype: Linetype) -> Result<(), CoreError> {
    if linetype.is_valid() {
        Ok(())
    } else {
        Err(CoreError::invalid(
            "a linetype needs a positive dash and a non-negative gap",
        ))
    }
}

fn create_layer(
    project: &mut Project,
    name: String,
    color: Option<Rgb>,
    linetype: Linetype,
    lineweight_mm: f64,
) -> Result<Applied, CoreError> {
    let name = name.trim().to_string();
    validate_layer_name(&name)?;
    validate_lineweight(lineweight_mm)?;
    validate_linetype(linetype)?;

    let level = active_level(project)?;
    if level.layer_by_name(&name).is_some() {
        return Err(CoreError::invalid(format!(
            "a layer named \"{name}\" already exists"
        )));
    }

    let id = LayerId(project.allocate_id());
    let mut layer = Layer::new(id, name);
    layer.color = color;
    layer.linetype = linetype;
    layer.lineweight_mm = lineweight_mm;
    active_level_mut(project)?.layers.push(layer);
    Ok(Applied {
        layer: Some(id),
        ..Applied::default()
    })
}

fn delete_layer(project: &mut Project, layer_id: LayerId) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let layer = level
        .layer(layer_id)
        .ok_or(CoreError::LayerNotFound(layer_id))?;
    if layer.is_default() {
        return Err(CoreError::DefaultLayer);
    }
    // Moving the contents automatically would silently change what is drawn;
    // the user is asked to move them first instead.
    if level.entity_count_on_layer(layer_id) > 0 {
        return Err(CoreError::LayerInUse(layer_id));
    }
    let level = active_level_mut(project)?;
    level.layers.retain(|layer| layer.id != layer_id);
    Ok(Applied::default())
}

fn set_layer_property(
    project: &mut Project,
    layer_id: LayerId,
    property: LayerProperty,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let existing = level
        .layer(layer_id)
        .ok_or(CoreError::LayerNotFound(layer_id))?;
    let mut candidate = existing.clone();

    match property {
        LayerProperty::Name(name) => {
            let name = name.trim().to_string();
            validate_layer_name(&name)?;
            let duplicate = level
                .layers
                .iter()
                .any(|layer| layer.id != layer_id && layer.name.eq_ignore_ascii_case(&name));
            if duplicate {
                return Err(CoreError::invalid(format!(
                    "a layer named \"{name}\" already exists"
                )));
            }
            candidate.name = name;
        }
        LayerProperty::Color(color) => candidate.color = color,
        LayerProperty::Linetype(linetype) => {
            validate_linetype(linetype)?;
            candidate.linetype = linetype;
        }
        LayerProperty::Lineweight(weight) => {
            validate_lineweight(weight)?;
            candidate.lineweight_mm = weight;
        }
        LayerProperty::Visible(visible) => candidate.visible = visible,
        LayerProperty::Locked(locked) => candidate.locked = locked,
        LayerProperty::Printable(printable) => candidate.printable = printable,
    }

    if !candidate.is_valid() {
        return Err(CoreError::invalid(
            "that change would leave the layer unusable",
        ));
    }

    let level = active_level_mut(project)?;
    if let Some(layer) = level.layer_mut(layer_id) {
        *layer = candidate;
    }
    Ok(Applied::default())
}

fn assign_entity_to_layer(
    project: &mut Project,
    entity: EntitySelector,
    layer_id: LayerId,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if level.layer(layer_id).is_none() {
        return Err(CoreError::LayerNotFound(layer_id));
    }
    if level.entity_layer(entity).is_none() {
        return Err(missing_entity(entity));
    }
    let level = active_level_mut(project)?;
    level.set_entity_layer(entity, layer_id);
    Ok(Applied::default())
}

fn missing_entity(entity: EntitySelector) -> CoreError {
    match entity {
        EntitySelector::Wall(id) => CoreError::WallNotFound(id),
        EntitySelector::Opening(id) => CoreError::OpeningNotFound(id),
        EntitySelector::Dimension(id) => CoreError::DimensionNotFound(id),
        EntitySelector::Label(id) => CoreError::LabelNotFound(id),
    }
}

fn create_layer_group(
    project: &mut Project,
    name: String,
    parent: Option<LayerGroupId>,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if let Some(parent_id) = parent {
        if level.layer_group(parent_id).is_none() {
            return Err(CoreError::LayerGroupNotFound(parent_id));
        }
    }
    let id = LayerGroupId(project.allocate_id());
    active_level_mut(project)?.add_layer_group(id, name)?;
    if let Some(parent_id) = parent {
        if let Some(group) = active_level_mut(project)?.layer_group_mut(id) {
            group.parent_id = Some(parent_id);
        }
    }
    Ok(Applied::default())
}

fn delete_layer_group(
    project: &mut Project,
    group_id: LayerGroupId,
    reassign_children: bool,
) -> Result<Applied, CoreError> {
    if active_level(project)?.layer_group(group_id).is_none() {
        return Err(CoreError::LayerGroupNotFound(group_id));
    }
    active_level_mut(project)?.remove_layer_group(group_id, reassign_children);
    Ok(Applied::default())
}

fn rename_layer_group(
    project: &mut Project,
    group_id: LayerGroupId,
    name: String,
) -> Result<Applied, CoreError> {
    if active_level(project)?.layer_group(group_id).is_none() {
        return Err(CoreError::LayerGroupNotFound(group_id));
    }
    active_level_mut(project)?.rename_layer_group(group_id, name)?;
    Ok(Applied::default())
}

fn assign_layer_to_group(
    project: &mut Project,
    layer_id: LayerId,
    group_id: Option<LayerGroupId>,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if level.layer(layer_id).is_none() {
        return Err(CoreError::LayerNotFound(layer_id));
    }
    if let Some(group_id) = group_id {
        if level.layer_group(group_id).is_none() {
            return Err(CoreError::LayerGroupNotFound(group_id));
        }
    }
    if layer_id == LayerId::DEFAULT {
        return Err(CoreError::invalid("the default layer cannot be grouped"));
    }
    let level = active_level_mut(project)?;
    if !level.assign_layer_to_group(layer_id, group_id) {
        return Err(CoreError::invalid("that layer cannot join that group"));
    }
    Ok(Applied::default())
}

fn set_layer_group_collapsed(
    project: &mut Project,
    group_id: LayerGroupId,
    collapsed: bool,
) -> Result<Applied, CoreError> {
    let changed = active_level_mut(project)?.set_layer_group_collapsed(group_id, collapsed);
    if !changed {
        return Err(CoreError::LayerGroupNotFound(group_id));
    }
    Ok(Applied::default())
}

fn save_layer_state(project: &mut Project, name: String) -> Result<Applied, CoreError> {
    active_level_mut(project)?.save_layer_state(name)?;
    Ok(Applied::default())
}

fn restore_layer_state(project: &mut Project, name: String) -> Result<Applied, CoreError> {
    active_level_mut(project)?.restore_layer_state(&name)?;
    Ok(Applied::default())
}

fn delete_layer_state(project: &mut Project, name: String) -> Result<Applied, CoreError> {
    let deleted = active_level_mut(project)?.delete_layer_state(&name);
    if !deleted {
        return Err(CoreError::invalid(format!("no layer state named '{name}'")));
    }
    Ok(Applied::default())
}

fn create_construction(
    project: &mut Project,
    kind: ConstructionKind,
) -> Result<Applied, CoreError> {
    if let Some(reason) = kind.invalid_reason() {
        return Err(CoreError::invalid(reason));
    }
    let id = ConstructionId(project.allocate_id());
    let entity = ConstructionEntity::new(id, kind);
    active_level_mut(project)?.construction.push(entity);
    Ok(Applied {
        construction: Some(id),
        ..Applied::default()
    })
}

fn delete_construction(project: &mut Project, id: ConstructionId) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    let before = level.construction.len();
    level.construction.retain(|entity| entity.id != id);
    if level.construction.len() == before {
        return Err(CoreError::ConstructionNotFound(id));
    }
    Ok(Applied::default())
}

fn add_level(project: &mut Project, name: String, elevation: f64) -> Result<Applied, CoreError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid("a level needs a name"));
    }
    if !elevation.is_finite() {
        return Err(CoreError::invalid("a level needs a finite elevation"));
    }
    let id = LevelId(project.allocate_id());
    project.levels.push(Level::new(id, trimmed, elevation));
    project.active_level = id;
    Ok(Applied {
        level: Some(id),
        ..Applied::default()
    })
}

fn delete_level(project: &mut Project, id: LevelId) -> Result<Applied, CoreError> {
    if project.levels.len() <= 1 {
        return Err(CoreError::LastLevel);
    }
    let before = project.levels.len();
    project.levels.retain(|l| l.id != id);
    if project.levels.len() == before {
        return Err(CoreError::LevelNotFound(id));
    }
    if project.active_level == id {
        if let Some(first) = project.levels.first() {
            project.active_level = first.id;
        }
    }
    Ok(Applied::default())
}

fn add_constraint(project: &mut Project, constraint: Constraint) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    let mut candidate = level.clone();
    candidate.constraints.push(constraint.clone());
    crate::constraint::validate_constraints(&candidate)?;
    let level = active_level_mut(project)?;
    level.constraints.push(constraint);
    Ok(Applied::default())
}

fn remove_constraint(project: &mut Project, index: usize) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    if index >= level.constraints.len() {
        return Err(CoreError::invalid("constraint index out of range"));
    }
    level.constraints.remove(index);
    Ok(Applied::default())
}

fn set_title_block(project: &mut Project, title_block: TitleBlock) -> Result<Applied, CoreError> {
    let title_block = TitleBlock {
        company: title_block.company.trim().to_string(),
        project_name: title_block.project_name.trim().to_string(),
        sheet_title: title_block.sheet_title.trim().to_string(),
        revision: title_block.revision.trim().to_string(),
        date: title_block.date.trim().to_string(),
        drawn_by: title_block.drawn_by.trim().to_string(),
        sheet_number: title_block.sheet_number,
    };
    title_block.validate()?;
    project.title_block = title_block;
    Ok(Applied::default())
}

fn validate_viewport(project: &Project, viewport: &Viewport) -> Result<(), CoreError> {
    if project.level(viewport.level).is_none() {
        return Err(CoreError::LevelNotFound(viewport.level));
    }
    if !viewport.is_valid() {
        return Err(CoreError::invalid(
            "a viewport needs a positive scale and a region with an area",
        ));
    }
    if !viewport.is_within_sheet() {
        return Err(CoreError::invalid(
            "a viewport region must lie on the sheet",
        ));
    }
    if viewport.caption.chars().count() > MAX_CAPTION_CHARS {
        return Err(CoreError::invalid(format!(
            "a viewport caption must be at most {MAX_CAPTION_CHARS} characters"
        )));
    }
    Ok(())
}

fn add_viewport(
    project: &mut Project,
    level: LevelId,
    region: Bounds,
    scale_denominator: u32,
    caption: String,
) -> Result<Applied, CoreError> {
    let caption = caption.trim().to_string();
    let viewport = Viewport::new(level, region, scale_denominator, caption);
    validate_viewport(project, &viewport)?;
    project.viewports.push(viewport);
    Ok(Applied::default())
}

fn remove_viewport(project: &mut Project, index: usize) -> Result<Applied, CoreError> {
    if index >= project.viewports.len() {
        return Err(CoreError::invalid("viewport index out of range"));
    }
    project.viewports.remove(index);
    Ok(Applied::default())
}

fn add_block_def(project: &mut Project, mut block: BlockDef) -> Result<Applied, CoreError> {
    block.name = block.name.trim().to_string();
    block.validate()?;
    let level = active_level(project)?;
    if level
        .block_defs
        .iter()
        .any(|d| d.name.eq_ignore_ascii_case(&block.name))
    {
        return Err(CoreError::invalid(format!(
            "a block named \"{}\" already exists",
            block.name
        )));
    }
    let level = active_level_mut(project)?;
    level.block_defs.push(block);
    Ok(Applied::default())
}

fn remove_block_def(project: &mut Project, block_id: BlockId) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if level.block_def(block_id).is_none() {
        return Err(CoreError::BlockDefNotFound(block_id));
    }
    if !level.block_instances_of_def(block_id).is_empty() {
        return Err(CoreError::BlockDefInUse(block_id));
    }
    let level = active_level_mut(project)?;
    let before = level.block_defs.len();
    level.block_defs.retain(|d| d.id != block_id);
    if level.block_defs.len() == before {
        return Err(CoreError::BlockDefNotFound(block_id));
    }
    Ok(Applied::default())
}

fn add_block_instance(
    project: &mut Project,
    block_id: BlockId,
    position: Point2,
) -> Result<Applied, CoreError> {
    if !position.is_finite() {
        return Err(CoreError::invalid(
            "a block instance needs a finite position",
        ));
    }
    if active_level(project)?.block_def(block_id).is_none() {
        return Err(CoreError::BlockDefNotFound(block_id));
    }
    let id = BlockId(project.allocate_id() as u32);
    let mut instance = BlockInstance::new(block_id, position);
    instance.id = id;
    {
        let level = active_level(project)?;
        let definition = level.block_def(block_id).expect("checked above");
        instance.sync_parameter_values(definition)?;
    }
    let level = active_level_mut(project)?;
    level.block_instances.push(instance);
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn remove_block_instance(project: &mut Project, block_id: BlockId) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if level.block_def(block_id).is_none() {
        return Err(CoreError::BlockDefNotFound(block_id));
    }
    let level = active_level_mut(project)?;
    level
        .block_instances
        .retain(|instance| instance.block_id != block_id);
    Ok(Applied::default())
}

fn delete_block_instance(
    project: &mut Project,
    block_instance_id: BlockId,
) -> Result<Applied, CoreError> {
    let level = active_level(project)?;
    if level.block_instance(block_instance_id).is_none() {
        return Err(CoreError::BlockInstanceNotFound(block_instance_id));
    }
    let level = active_level_mut(project)?;
    level
        .block_instances
        .retain(|instance| instance.id != block_instance_id);
    Ok(Applied::default())
}

fn move_block_instance(
    project: &mut Project,
    id: BlockId,
    position: Point2,
) -> Result<Applied, CoreError> {
    if !position.is_finite() {
        return Err(CoreError::invalid(
            "a block instance needs a finite position",
        ));
    }
    let level = active_level_mut(project)?;
    level.move_block_instance(id, position)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn rotate_block_instance(
    project: &mut Project,
    id: BlockId,
    rotation: f64,
) -> Result<Applied, CoreError> {
    if !rotation.is_finite() {
        return Err(CoreError::invalid(
            "a block instance needs a finite rotation",
        ));
    }
    let level = active_level_mut(project)?;
    level.rotate_block_instance(id, rotation)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn flip_block_instance(project: &mut Project, id: BlockId) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    level.flip_block_instance(id)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn grip_block_instance(
    project: &mut Project,
    id: BlockId,
    grip_index: usize,
) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    level.grip_block_instance(id, grip_index)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn move_block_instance_grip(
    project: &mut Project,
    id: BlockId,
    grip_index: usize,
    delta: Point2,
) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    level.move_block_instance_grip(id, grip_index, delta)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

fn release_block_instance_grip(project: &mut Project, id: BlockId) -> Result<Applied, CoreError> {
    let level = active_level_mut(project)?;
    level.release_block_instance_grip(id)?;
    Ok(Applied {
        block_instance: Some(id),
        ..Applied::default()
    })
}

/// Declare a parameter on a definition (T-228 P1). The name must be unique
/// within the definition (case-insensitive), the parameter must pass its own
/// rules, and every instance of the definition gains the default value in the
/// new positional slot.
fn add_block_parameter(
    project: &mut Project,
    block_id: BlockId,
    mut parameter: BlockParameter,
) -> Result<Applied, CoreError> {
    parameter.name = parameter.name.trim().to_string();
    parameter.validate()?;
    {
        let level = active_level(project)?;
        let definition = level
            .block_def(block_id)
            .ok_or(CoreError::BlockDefNotFound(block_id))?;
        if definition
            .parameters
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&parameter.name))
        {
            return Err(CoreError::invalid(format!(
                "a parameter named \"{}\" already exists",
                parameter.name
            )));
        }
        if definition.parameters.iter().any(|p| p.id == parameter.id) {
            return Err(CoreError::invalid(format!(
                "parameter #{} already exists",
                parameter.id
            )));
        }
    }
    let level = active_level_mut(project)?;
    let definition = level.block_def_mut(block_id).expect("checked above");
    let new_default = parameter.default;
    definition.parameters.push(parameter);
    // Keep every instance's existing values and append the new parameter's
    // default in its slot, so editing one instance never resets the others.
    for instance in level.block_instances_of_def_mut(block_id) {
        instance.parameter_values.push(new_default);
    }
    Ok(Applied::default())
}

/// Remove a parameter from a definition. The value slots of every instance of
/// the definition shrink with it, keeping the positional mapping intact; the
/// definition cannot be removed while instances remain (existing rule).
fn remove_block_parameter(
    project: &mut Project,
    block_id: BlockId,
    parameter_id: u32,
) -> Result<Applied, CoreError> {
    let index = {
        let level = active_level(project)?;
        let definition = level
            .block_def(block_id)
            .ok_or(CoreError::BlockDefNotFound(block_id))?;
        definition
            .parameters
            .iter()
            .position(|p| p.id == parameter_id)
            .ok_or_else(|| {
                CoreError::invalid(format!(
                    "block {} has no parameter #{}",
                    block_id, parameter_id
                ))
            })?
    };
    let level = active_level_mut(project)?;
    let definition = level.block_def_mut(block_id).expect("checked above");
    definition.parameters.remove(index);
    for instance in level.block_instances_of_def_mut(block_id) {
        if index < instance.parameter_values.len() {
            instance.parameter_values.remove(index);
        }
    }
    Ok(Applied::default())
}

/// Set one instance's parameter value. The value must be finite, land on the
/// parameter's step grid measured from `min`, and stay inside `[min, max]`;
/// a rejected set leaves the instance as it was.
fn set_instance_parameter(
    project: &mut Project,
    block_instance_id: BlockId,
    parameter_id: u32,
    value: f64,
) -> Result<Applied, CoreError> {
    if !value.is_finite() {
        return Err(CoreError::invalid("a block parameter needs a finite value"));
    }
    let index = {
        let level = active_level(project)?;
        let instance = level
            .block_instance(block_instance_id)
            .ok_or(CoreError::BlockInstanceNotFound(block_instance_id))?;
        let definition = level
            .block_def(instance.block_id)
            .ok_or(CoreError::BlockDefNotFound(instance.block_id))?;
        let position = definition
            .parameters
            .iter()
            .position(|p| p.id == parameter_id)
            .ok_or_else(|| {
                CoreError::invalid(format!(
                    "block {} has no parameter #{}",
                    instance.block_id, parameter_id
                ))
            })?;
        let parameter = &definition.parameters[position];
        if value < parameter.min || value > parameter.max {
            return Err(CoreError::invalid(format!(
                "parameter \"{}\" must be between {} and {} (received {})",
                parameter.name, parameter.min, parameter.max, value
            )));
        }
        if !parameter.on_step(value) {
            return Err(CoreError::invalid(format!(
                "parameter \"{}\" must land on its {} mm step grid",
                parameter.name, parameter.step
            )));
        }
        position
    };
    let level = active_level_mut(project)?;
    let instance = level
        .block_instance_mut(block_instance_id)
        .expect("checked above");
    instance.set_parameter_value(index, value)?;
    Ok(Applied {
        block_instance: Some(block_instance_id),
        ..Applied::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimension::DEFAULT_WITNESS_GAP;
    use crate::project::Project;

    fn empty_project() -> Project {
        Project::new("Test plan", 1_760_000_000)
    }

    fn add(project: &mut Project, start: (f64, f64), end: (f64, f64)) -> WallId {
        apply_command(
            project,
            Command::AddWall {
                start: Point2::new(start.0, start.1),
                end: Point2::new(end.0, end.1),
                thickness: 200.0,
                height: 2800.0,
            },
        )
        .expect("add wall")
        .wall
        .expect("wall id")
    }

    #[test]
    fn adding_a_wall_allocates_an_id() {
        let mut project = empty_project();
        let id = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        assert_eq!(project.wall_count(), 1);
        assert!(project.active_level().expect("level").wall(id).is_some());
    }

    #[test]
    fn zero_length_walls_are_rejected() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::AddWall {
                start: Point2::new(500.0, 500.0),
                end: Point2::new(505.0, 500.0),
                thickness: 200.0,
                height: 2800.0,
            },
        )
        .expect_err("too short");
        assert!(error.to_string().contains("at least 10 mm"));
    }

    #[test]
    fn deleting_a_wall_removes_its_openings() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        apply_command(
            &mut project,
            Command::PlaceOpening {
                kind: OpeningKind::Door,
                host: wall,
                offset: 2000.0,
            },
        )
        .expect("place door");
        assert_eq!(project.opening_count(), 1);
        apply_command(&mut project, Command::DeleteWall { id: wall }).expect("delete wall");
        assert_eq!(project.wall_count(), 0);
        assert_eq!(
            project.opening_count(),
            0,
            "hosted openings go with the wall"
        );
    }

    #[test]
    fn moving_a_wall_that_would_strand_an_opening_is_refused() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        apply_command(
            &mut project,
            Command::PlaceOpening {
                kind: OpeningKind::Door,
                host: wall,
                offset: 3550.0,
            },
        )
        .expect("door near the end");
        let error = apply_command(
            &mut project,
            Command::MoveWall {
                id: wall,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(3000.0, 0.0),
            },
        )
        .expect_err("door would fall off the end");
        assert!(error.to_string().contains("no longer fit"));
        // The wall is untouched after a rejected command.
        let length = project
            .active_level()
            .expect("level")
            .wall(wall)
            .expect("wall")
            .length();
        assert!((length - 4000.0).abs() < 1e-9);
    }

    #[test]
    fn overlapping_openings_are_refused() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        apply_command(
            &mut project,
            Command::PlaceOpening {
                kind: OpeningKind::Window,
                host: wall,
                offset: 1500.0,
            },
        )
        .expect("first window");
        let error = apply_command(
            &mut project,
            Command::PlaceOpening {
                kind: OpeningKind::Window,
                host: wall,
                offset: 1600.0,
            },
        )
        .expect_err("overlap");
        assert!(error.to_string().contains("overlap"));
        assert_eq!(project.opening_count(), 1);
    }

    #[test]
    fn the_last_level_cannot_be_deleted() {
        let mut project = empty_project();
        let active = project.active_level;
        let error = apply_command(&mut project, Command::DeleteLevel { id: active })
            .expect_err("last level");
        assert!(matches!(error, CoreError::LastLevel));
    }

    #[test]
    fn a_second_level_becomes_active() {
        let mut project = empty_project();
        let applied = apply_command(
            &mut project,
            Command::AddLevel {
                name: "Level 1".into(),
                elevation: 3000.0,
            },
        )
        .expect("add level");
        assert_eq!(project.levels.len(), 2);
        assert_eq!(project.active_level, applied.level.expect("level id"));
    }

    #[test]
    fn opening_kind_can_be_switched() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        apply_command(
            &mut project,
            Command::PlaceOpening {
                kind: OpeningKind::Door,
                host: wall,
                offset: 2000.0,
            },
        )
        .expect("place door");
        let id = project
            .active_level()
            .expect("level")
            .openings
            .first()
            .expect("door")
            .id;
        apply_command(
            &mut project,
            Command::SetOpeningKind {
                id,
                kind: OpeningKind::Window,
            },
        )
        .expect("switch kind");
        let opening = project
            .active_level()
            .expect("level")
            .opening(id)
            .expect("opening");
        assert_eq!(opening.kind, OpeningKind::Window);
        assert!(project.validate().is_ok());
    }

    fn place_horizontal(project: &mut Project) -> DimensionId {
        apply_command(
            project,
            Command::PlaceDimension {
                kind: DimensionKind::LinearHorizontal,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(3000.0, 0.0),
                offset: 500.0,
            },
        )
        .expect("place dimension")
        .dimension
        .expect("dimension id")
    }

    #[test]
    fn placing_a_dimension_returns_its_id() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        assert_eq!(project.dimension_count(), 1);
        assert!(project
            .active_level()
            .expect("level")
            .dimension(id)
            .is_some());
    }

    #[test]
    fn zero_length_dimensions_are_rejected() {
        let mut project = empty_project();
        let before = project.next_id;
        let error = apply_command(
            &mut project,
            Command::PlaceDimension {
                kind: DimensionKind::Aligned,
                start: Point2::new(500.0, 500.0),
                end: Point2::new(500.0, 500.0),
                offset: 500.0,
            },
        )
        .expect_err("zero length");
        assert!(error.to_string().contains("different measured points"));
        assert_eq!(project.dimension_count(), 0);
        assert_eq!(project.next_id, before, "a rejected command burns no id");
    }

    #[test]
    fn dimension_offsets_must_be_positive() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::PlaceDimension {
                kind: DimensionKind::LinearHorizontal,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(3000.0, 0.0),
                offset: 0.0,
            },
        )
        .expect_err("zero offset");
        assert!(error.to_string().contains("greater than zero"));
        assert_eq!(project.dimension_count(), 0);
    }

    #[test]
    fn a_dimension_can_be_moved_and_deleted() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::MoveDimension {
                id,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4000.0, 0.0),
            },
        )
        .expect("move dimension");
        let dimension = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!((dimension.length() - 4000.0).abs() < 1e-9);

        apply_command(&mut project, Command::DeleteDimension { id }).expect("delete dimension");
        assert_eq!(project.dimension_count(), 0);
        let error =
            apply_command(&mut project, Command::DeleteDimension { id }).expect_err("already gone");
        assert!(matches!(error, CoreError::DimensionNotFound(_)));
    }

    #[test]
    fn a_dimension_offset_can_be_changed() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::SetDimensionOffset { id, offset: 800.0 },
        )
        .expect("set offset");
        let offset = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .offset;
        assert_eq!(offset, 800.0);

        let error = apply_command(
            &mut project,
            Command::SetDimensionOffset { id, offset: 0.0 },
        )
        .expect_err("zero offset");
        assert!(error.to_string().contains("greater than zero"));
        let offset = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .offset;
        assert_eq!(offset, 800.0, "a rejected change leaves the offset alone");
    }

    #[test]
    fn a_placed_dimension_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let id = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearVertical,
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(0.0, 2000.0),
                    offset: 500.0,
                },
                1_760_000_100,
            )
            .expect("place dimension")
            .dimension
            .expect("dimension id");
        assert!(document.undo(1_760_000_200));
        assert_eq!(document.project().dimension_count(), 0);
        assert!(document.redo(1_760_000_300));
        assert_eq!(document.project().dimension_count(), 1);
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .is_some());
    }

    #[test]
    fn switching_a_dimension_kind_revalidates() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        // The two points share a y, so a vertical measure of them is zero and
        // the switch must be refused.
        let error = apply_command(
            &mut project,
            Command::SetDimensionKind {
                id,
                kind: DimensionKind::LinearVertical,
            },
        )
        .expect_err("a vertical measure of a horizontal pair is zero");
        assert!(error.to_string().contains("different measured points"));
        let kind = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .kind;
        assert_eq!(
            kind,
            DimensionKind::LinearHorizontal,
            "a rejected change leaves the kind alone"
        );

        apply_command(
            &mut project,
            Command::SetDimensionKind {
                id,
                kind: DimensionKind::Aligned,
            },
        )
        .expect("aligned always measures something");
        let kind = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .kind;
        assert_eq!(kind, DimensionKind::Aligned);
    }

    #[test]
    fn dimension_extension_lines_can_be_toggled() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::SetDimensionExtensionLines {
                id,
                extension_lines: false,
            },
        )
        .expect("hide extension lines");
        let extension_lines = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .extension_lines;
        assert!(!extension_lines);

        apply_command(
            &mut project,
            Command::SetDimensionExtensionLines {
                id,
                extension_lines: true,
            },
        )
        .expect("show extension lines");
        let extension_lines = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .extension_lines;
        assert!(extension_lines);
    }

    fn dimension_anchor(project: &Project, id: DimensionId) -> Option<DimensionAnchor> {
        project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .start_anchor
    }

    #[test]
    fn a_dimension_can_be_anchored_to_a_wall() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id,
                anchor: Some(DimensionAnchor::anchored(wall, 0.25, false)),
            },
        )
        .expect("anchor the start");
        let anchor = dimension_anchor(&project, id).expect("start anchor");
        assert_eq!(anchor.wall_id().unwrap(), wall);
        assert_eq!(anchor.param().unwrap(), 0.25);
        assert!(!anchor.perpendicular());
        assert!(
            project
                .active_level()
                .expect("level")
                .dimension(id)
                .expect("dimension")
                .end_anchor
                .is_none(),
            "only the requested end is anchored"
        );

        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor { id, anchor: None },
        )
        .expect("clear the start anchor");
        assert!(dimension_anchor(&project, id).is_none());
    }

    #[test]
    fn a_dimension_start_anchor_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let wall = document
            .apply(
                Command::AddWall {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(4000.0, 0.0),
                    thickness: 200.0,
                    height: 2800.0,
                },
                1_760_000_010,
            )
            .expect("wall")
            .wall
            .expect("wall id");
        let id = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 500.0),
                    end: Point2::new(3000.0, 500.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("place dimension")
            .dimension
            .expect("dim id");

        // Apply anchor
        document
            .apply(
                Command::SetDimensionStartAnchor {
                    id,
                    anchor: Some(DimensionAnchor::anchored(wall, 0.3, false)),
                },
                1_760_000_030,
            )
            .expect("anchor start");
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.start_anchor.is_some());
        assert_eq!(dim.start_anchor.unwrap().param().unwrap(), 0.3);

        // Undo: anchor cleared
        assert!(document.undo(1_760_000_040));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.start_anchor.is_none(), "undo clears the start anchor");

        // Redo: anchor restored
        assert!(document.redo(1_760_000_050));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.start_anchor.is_some());
        assert_eq!(
            dim.start_anchor.unwrap().param().unwrap(),
            0.3,
            "redo restores the start anchor"
        );
    }

    #[test]
    fn a_dimension_end_anchor_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let wall = document
            .apply(
                Command::AddWall {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(4000.0, 0.0),
                    thickness: 200.0,
                    height: 2800.0,
                },
                1_760_000_010,
            )
            .expect("wall")
            .wall
            .expect("wall id");
        let id = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 500.0),
                    end: Point2::new(3000.0, 500.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("place dimension")
            .dimension
            .expect("dim id");

        // Apply anchor
        document
            .apply(
                Command::SetDimensionEndAnchor {
                    id,
                    anchor: Some(DimensionAnchor::anchored(wall, 0.7, true)),
                },
                1_760_000_030,
            )
            .expect("anchor end");
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.end_anchor.is_some());
        let anchor = dim.end_anchor.unwrap();
        assert_eq!(anchor.param().unwrap(), 0.7);
        assert!(anchor.perpendicular());

        // Undo: anchor cleared
        assert!(document.undo(1_760_000_040));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.end_anchor.is_none(), "undo clears the end anchor");

        // Redo: anchor restored
        assert!(document.redo(1_760_000_050));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert!(dim.end_anchor.is_some());
        let anchor = dim.end_anchor.unwrap();
        assert_eq!(anchor.param().unwrap(), 0.7);
        assert!(
            anchor.perpendicular(),
            "redo restores the perpendicular flag"
        );
    }

    #[test]
    fn an_anchor_parameter_must_lie_on_its_wall() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let id = place_horizontal(&mut project);
        let error = apply_command(
            &mut project,
            Command::SetDimensionEndAnchor {
                id,
                anchor: Some(DimensionAnchor::anchored(wall, 1.5, false)),
            },
        )
        .expect_err("past the end of the wall");
        assert!(error.to_string().contains("between the ends"));

        let error = apply_command(
            &mut project,
            Command::SetDimensionEndAnchor {
                id,
                anchor: Some(DimensionAnchor::anchored(wall, f64::NAN, false)),
            },
        )
        .expect_err("not a number");
        assert!(error.to_string().contains("between the ends"));

        assert!(
            project
                .active_level()
                .expect("level")
                .dimension(id)
                .expect("dimension")
                .end_anchor
                .is_none(),
            "a rejected anchor leaves the dimension alone"
        );
    }

    #[test]
    fn witness_margins_can_be_set() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::SetDimensionWitnessGap { id, gap: 150.0 },
        )
        .expect("set the gap");
        apply_command(
            &mut project,
            Command::SetDimensionWitnessOverrun { id, overrun: 75.0 },
        )
        .expect("set the overrun");
        let dimension = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert_eq!(dimension.witness_gap, 150.0);
        assert_eq!(dimension.witness_overrun, 75.0);
    }

    #[test]
    fn witness_margins_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let id = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 500.0),
                    end: Point2::new(3000.0, 500.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("place dimension")
            .dimension
            .expect("dim id");

        // Apply witness margin settings
        document
            .apply(
                Command::SetDimensionWitnessGap { id, gap: 100.0 },
                1_760_000_030,
            )
            .expect("set gap");
        document
            .apply(
                Command::SetDimensionWitnessOverrun { id, overrun: 50.0 },
                1_760_000_040,
            )
            .expect("set overrun");

        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert_eq!(dim.witness_gap, 100.0);
        assert_eq!(dim.witness_overrun, 50.0);

        // Undo both changes
        assert!(document.undo(1_760_000_050));
        assert!(document.undo(1_760_000_060));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert_eq!(
            dim.witness_gap, DEFAULT_WITNESS_GAP,
            "undo restores default gap"
        );
        assert_eq!(dim.witness_overrun, 100.0, "undo restores default overrun");

        // Redo both changes
        assert!(document.redo(1_760_000_070));
        assert!(document.redo(1_760_000_080));
        let dim = document
            .project()
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert_eq!(dim.witness_gap, 100.0, "redo restores the gap");
        assert_eq!(dim.witness_overrun, 50.0, "redo restores the overrun");
    }

    #[test]
    fn witness_margins_must_be_distances() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        let error = apply_command(
            &mut project,
            Command::SetDimensionWitnessGap { id, gap: -1.0 },
        )
        .expect_err("a negative gap");
        assert!(error.to_string().contains("zero or more"));

        let error = apply_command(
            &mut project,
            Command::SetDimensionWitnessOverrun {
                id,
                overrun: f64::INFINITY,
            },
        )
        .expect_err("an infinite overrun");
        assert!(error.to_string().contains("zero or more"));

        let gap = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .witness_gap;
        assert_eq!(gap, DEFAULT_WITNESS_GAP, "a rejected margin is ignored");
    }

    #[test]
    fn a_dimension_label_precision_can_be_set() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::SetDimensionPrecision { id, precision: 2 },
        )
        .expect("set the label precision");
        let dimension = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension");
        assert_eq!(dimension.label_precision, 2);
        assert!(project.validate().is_ok());

        // The setting survives a save and a load.
        let json = crate::persistence::to_json(&project).expect("serialize the project");
        let reloaded = crate::persistence::from_json(&json).expect("reload the project");
        let precision = reloaded
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .label_precision;
        assert_eq!(precision, 2);
    }

    #[test]
    fn a_dimension_label_precision_is_bounded() {
        let mut project = empty_project();
        let id = place_horizontal(&mut project);
        let error = apply_command(
            &mut project,
            Command::SetDimensionPrecision { id, precision: 5 },
        )
        .expect_err("five decimal places is one too many");
        assert!(error.to_string().contains("at most 4 decimal places"));

        let precision = project
            .active_level()
            .expect("level")
            .dimension(id)
            .expect("dimension")
            .label_precision;
        assert_eq!(precision, 0, "a rejected precision leaves the label alone");
    }

    #[test]
    fn anchoring_a_missing_dimension_reports_it_gone() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let missing = DimensionId(999);
        let error = apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id: missing,
                anchor: Some(DimensionAnchor::anchored(wall, 0.5, false)),
            },
        )
        .expect_err("no such dimension");
        let CoreError::DimensionNotFound(id) = error else {
            panic!("expected a missing-dimension error");
        };
        assert_eq!(id, missing);

        let error = apply_command(
            &mut project,
            Command::SetDimensionEndAnchor {
                id: missing,
                anchor: None,
            },
        )
        .expect_err("no such dimension");
        assert!(matches!(error, CoreError::DimensionNotFound(_)));

        let error = apply_command(
            &mut project,
            Command::SetDimensionWitnessGap {
                id: missing,
                gap: 100.0,
            },
        )
        .expect_err("no such dimension");
        assert!(matches!(error, CoreError::DimensionNotFound(_)));
    }

    #[test]
    fn the_new_dimension_commands_round_trip_through_json() {
        let commands = [
            Command::SetDimensionStartAnchor {
                id: DimensionId(3),
                anchor: Some(DimensionAnchor::anchored(WallId(7), 0.5, false)),
            },
            Command::SetDimensionEndAnchor {
                id: DimensionId(3),
                anchor: None,
            },
            Command::SetDimensionWitnessGap {
                id: DimensionId(3),
                gap: 150.0,
            },
            Command::SetDimensionWitnessOverrun {
                id: DimensionId(3),
                overrun: 50.0,
            },
            Command::SetDimensionPrecision {
                id: DimensionId(3),
                precision: 2,
            },
        ];
        for command in commands {
            let json = serde_json::to_string(&command).expect("serialize");
            let back: Command = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, command);
        }
    }

    fn add_label(project: &mut Project, text: &str) -> LabelId {
        apply_command(
            project,
            Command::PlaceLabel {
                anchor: Point2::new(1000.0, 500.0),
                text: text.into(),
            },
        )
        .expect("place label")
        .label
        .expect("label id")
    }

    #[test]
    fn placing_a_label_returns_its_id() {
        use crate::label::DEFAULT_LABEL_HEIGHT_MM;

        let mut project = empty_project();
        let id = add_label(&mut project, "  Living room  ");
        let level = project.active_level().expect("level");
        assert_eq!(level.labels.len(), 1);
        let label = level.label(id).expect("label");
        assert_eq!(label.text, "Living room", "text is trimmed on placement");
        assert_eq!(label.anchor, Point2::new(1000.0, 500.0));
        assert_eq!(label.height_mm, DEFAULT_LABEL_HEIGHT_MM);
    }

    #[test]
    fn a_rejected_label_burns_no_id() {
        let mut project = empty_project();
        let before = project.next_id;
        let error = apply_command(
            &mut project,
            Command::PlaceLabel {
                anchor: Point2::new(1000.0, 500.0),
                text: "   ".into(),
            },
        )
        .expect_err("blank text");
        assert!(error.to_string().contains("some text"));
        assert_eq!(project.active_level().expect("level").labels.len(), 0);
        assert_eq!(project.next_id, before, "a rejected command burns no id");
    }

    #[test]
    fn setting_label_text_rejects_blank() {
        let mut project = empty_project();
        let id = add_label(&mut project, "Hall");
        let error = apply_command(
            &mut project,
            Command::SetLabelText {
                id,
                text: " ".into(),
            },
        )
        .expect_err("blank text");
        assert!(error.to_string().contains("some text"));
        let text = project
            .active_level()
            .expect("level")
            .label(id)
            .expect("label")
            .text
            .clone();
        assert_eq!(text, "Hall", "a rejected change leaves the text alone");

        apply_command(
            &mut project,
            Command::SetLabelText {
                id,
                text: "Corridor".into(),
            },
        )
        .expect("set text");
        let text = project
            .active_level()
            .expect("level")
            .label(id)
            .expect("label")
            .text
            .clone();
        assert_eq!(text, "Corridor");
    }

    #[test]
    fn moving_a_label_moves_its_anchor() {
        let mut project = empty_project();
        let id = add_label(&mut project, "Hall");
        apply_command(
            &mut project,
            Command::MoveLabel {
                id,
                anchor: Point2::new(2500.0, 1750.0),
            },
        )
        .expect("move label");
        let anchor = project
            .active_level()
            .expect("level")
            .label(id)
            .expect("label")
            .anchor;
        assert_eq!(anchor, Point2::new(2500.0, 1750.0));
    }

    #[test]
    fn deleting_a_label_removes_it_once() {
        let mut project = empty_project();
        let id = add_label(&mut project, "Hall");
        apply_command(&mut project, Command::DeleteLabel { id }).expect("delete label");
        assert_eq!(project.active_level().expect("level").labels.len(), 0);
        let error =
            apply_command(&mut project, Command::DeleteLabel { id }).expect_err("already gone");
        assert!(matches!(error, CoreError::LabelNotFound(_)));
    }

    #[test]
    fn a_deleted_label_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let id = document
            .apply(
                Command::PlaceLabel {
                    anchor: Point2::new(1000.0, 500.0),
                    text: "Hall".into(),
                },
                1_760_000_100,
            )
            .expect("place label")
            .label
            .expect("label id");
        document
            .apply(Command::DeleteLabel { id }, 1_760_000_200)
            .expect("delete label");
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .label(id)
            .is_none());
        assert!(document.undo(1_760_000_300));
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .label(id)
            .is_some());
        assert!(document.redo(1_760_000_400));
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .label(id)
            .is_none());
    }

    fn add_layer(project: &mut Project, name: &str) -> LayerId {
        let command = Command::CreateLayer {
            name: name.into(),
            color: None,
            linetype: Linetype::Continuous,
            lineweight_mm: 0.25,
        };
        apply_command(project, command)
            .expect("create layer")
            .layer
            .expect("layer id")
    }

    #[test]
    fn creating_a_layer_returns_its_id() {
        let mut project = empty_project();
        let id = add_layer(&mut project, "Walls");
        assert_ne!(id, LayerId::DEFAULT);
        let layer = project
            .active_level()
            .expect("level")
            .layer(id)
            .expect("layer");
        assert_eq!(layer.name, "Walls");
        assert!(layer.visible);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn a_rejected_layer_burns_no_id() {
        let mut project = empty_project();
        let before = project.next_id;
        let applied = apply_command(
            &mut project,
            Command::CreateLayer {
                name: "Walls".into(),
                color: None,
                linetype: Linetype::Continuous,
                lineweight_mm: 0.25,
            },
        )
        .expect("first layer");
        assert!(applied.layer.is_some());
        let error = apply_command(
            &mut project,
            Command::CreateLayer {
                name: "walls".into(),
                color: None,
                linetype: Linetype::Continuous,
                lineweight_mm: 0.25,
            },
        )
        .expect_err("duplicate name");
        assert!(error.to_string().contains("already exists"));
        assert_eq!(project.next_id, before + 1, "only the first created an id");
    }

    #[test]
    fn a_zero_lineweight_layer_is_refused() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::CreateLayer {
                name: "Bad".into(),
                color: None,
                linetype: Linetype::Continuous,
                lineweight_mm: 0.0,
            },
        )
        .expect_err("lineweight too small");
        assert!(error.to_string().contains("lineweight"));
        assert_eq!(
            project.active_level().expect("level").layers.len(),
            1,
            "only the default layer remains"
        );
    }

    fn group_id(project: &Project, name: &str) -> LayerGroupId {
        project
            .active_level()
            .expect("level")
            .layer_group_by_name(name)
            .expect("group")
            .id
    }

    #[test]
    fn layer_group_commands_create_rename_and_delete() {
        let mut project = empty_project();
        apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "Architectural".into(),
                parent: None,
            },
        )
        .expect("create group");
        let group = group_id(&project, "Architectural");

        // Duplicate and blank names are refused.
        let error = apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "architectural".into(),
                parent: None,
            },
        )
        .expect_err("duplicate group name");
        assert!(error.to_string().contains("already exists"));
        let error = apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "   ".into(),
                parent: None,
            },
        )
        .expect_err("blank group name");
        assert!(error.to_string().contains("cannot be empty"));

        apply_command(
            &mut project,
            Command::RenameLayerGroup {
                group_id: group,
                name: "Architecture".into(),
            },
        )
        .expect("rename group");
        let renamed = project
            .active_level()
            .expect("level")
            .layer_group(group)
            .expect("renamed group")
            .name
            .clone();
        assert_eq!(renamed, "Architecture");

        apply_command(
            &mut project,
            Command::DeleteLayerGroup {
                group_id: group,
                reassign_children: true,
            },
        )
        .expect("delete group");
        assert!(project
            .active_level()
            .expect("level")
            .layer_group(group)
            .is_none());
        let error = apply_command(
            &mut project,
            Command::DeleteLayerGroup {
                group_id: group,
                reassign_children: false,
            },
        )
        .expect_err("group is gone");
        assert!(error.to_string().contains("does not exist"));
    }

    #[test]
    fn a_layer_joins_and_leaves_a_group_through_commands() {
        let mut project = empty_project();
        let layer = add_layer(&mut project, "Walls");
        apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "Structure".into(),
                parent: None,
            },
        )
        .expect("create group");
        let group = group_id(&project, "Structure");

        apply_command(
            &mut project,
            Command::AssignLayerToGroup {
                layer_id: layer,
                group_id: Some(group),
            },
        )
        .expect("assign layer");
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .layers_in_group(group)
                .len(),
            1
        );

        apply_command(
            &mut project,
            Command::AssignLayerToGroup {
                layer_id: layer,
                group_id: None,
            },
        )
        .expect("remove from group");
        assert!(project
            .active_level()
            .expect("level")
            .layers_in_group(group)
            .is_empty());

        // The default layer may not be grouped.
        let error = apply_command(
            &mut project,
            Command::AssignLayerToGroup {
                layer_id: LayerId::DEFAULT,
                group_id: Some(group),
            },
        )
        .expect_err("default layer");
        assert!(error.to_string().contains("default layer"));

        // Missing layers and groups are reported.
        let error = apply_command(
            &mut project,
            Command::AssignLayerToGroup {
                layer_id: LayerId(999),
                group_id: Some(group),
            },
        )
        .expect_err("missing layer");
        assert!(error.to_string().contains("does not exist"));
        let error = apply_command(
            &mut project,
            Command::AssignLayerToGroup {
                layer_id: layer,
                group_id: Some(LayerGroupId(999)),
            },
        )
        .expect_err("missing group");
        assert!(error.to_string().contains("does not exist"));
    }

    #[test]
    fn nested_layer_groups_reassign_children_on_delete() {
        let mut project = empty_project();
        apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "Parent".into(),
                parent: None,
            },
        )
        .expect("parent group");
        let parent = group_id(&project, "Parent");
        apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "Child".into(),
                parent: Some(parent),
            },
        )
        .expect("child group");
        let child = group_id(&project, "Child");
        let child_parent = project
            .active_level()
            .expect("level")
            .layer_group(child)
            .expect("child")
            .parent_id;
        assert_eq!(child_parent, Some(parent));

        // A missing parent is refused.
        let error = apply_command(
            &mut project,
            Command::CreateLayerGroup {
                name: "Orphan".into(),
                parent: Some(LayerGroupId(999)),
            },
        )
        .expect_err("missing parent");
        assert!(error.to_string().contains("does not exist"));

        apply_command(
            &mut project,
            Command::DeleteLayerGroup {
                group_id: parent,
                reassign_children: false,
            },
        )
        .expect("delete parent");
        let level = project.active_level().expect("level");
        let survivor = level.layer_group(child).expect("child survives");
        assert_eq!(survivor.parent_id, None);
        assert_eq!(survivor.name, "Child");

        // Collapsing works through a command too.
        apply_command(
            &mut project,
            Command::SetLayerGroupCollapsed {
                group_id: child,
                collapsed: true,
            },
        )
        .expect("collapse");
        assert!(
            project
                .active_level()
                .expect("level")
                .layer_group(child)
                .expect("child")
                .is_collapsed
        );
        let error = apply_command(
            &mut project,
            Command::SetLayerGroupCollapsed {
                group_id: LayerGroupId(999),
                collapsed: true,
            },
        )
        .expect_err("missing group");
        assert!(error.to_string().contains("does not exist"));
    }

    #[test]
    fn layer_state_commands_save_restore_and_delete() {
        let mut project = empty_project();
        let layer = add_layer(&mut project, "Walls");

        apply_command(
            &mut project,
            Command::SaveLayerState {
                name: "All Visible".into(),
            },
        )
        .expect("save state");
        assert_eq!(project.active_level().expect("level").layer_states.len(), 1);

        apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: layer,
                property: LayerProperty::Visible(false),
            },
        )
        .expect("hide layer");
        apply_command(
            &mut project,
            Command::RestoreLayerState {
                name: "all visible".into(),
            },
        )
        .expect("restore state");
        assert!(
            project
                .active_level()
                .expect("level")
                .layer(layer)
                .expect("layer")
                .visible
        );

        let error = apply_command(
            &mut project,
            Command::RestoreLayerState {
                name: "missing".into(),
            },
        )
        .expect_err("unknown state");
        assert!(error.to_string().contains("no layer state named"));

        apply_command(
            &mut project,
            Command::DeleteLayerState {
                name: "ALL VISIBLE".into(),
            },
        )
        .expect("delete state");
        assert_eq!(project.active_level().expect("level").layer_states.len(), 0);
        let error = apply_command(
            &mut project,
            Command::DeleteLayerState {
                name: "ALL VISIBLE".into(),
            },
        )
        .expect_err("already deleted");
        assert!(error.to_string().contains("no layer state named"));
    }

    #[test]
    fn the_layer_group_and_state_commands_round_trip_through_json() {
        let commands = [
            Command::CreateLayerGroup {
                name: "Architectural".into(),
                parent: Some(LayerGroupId(7)),
            },
            Command::DeleteLayerGroup {
                group_id: LayerGroupId(7),
                reassign_children: true,
            },
            Command::RenameLayerGroup {
                group_id: LayerGroupId(7),
                name: "Architecture".into(),
            },
            Command::AssignLayerToGroup {
                layer_id: LayerId(2),
                group_id: Some(LayerGroupId(7)),
            },
            Command::SetLayerGroupCollapsed {
                group_id: LayerGroupId(7),
                collapsed: true,
            },
            Command::SaveLayerState {
                name: "All Visible".into(),
            },
            Command::RestoreLayerState {
                name: "All Visible".into(),
            },
            Command::DeleteLayerState {
                name: "All Visible".into(),
            },
        ];
        for command in commands {
            let json = serde_json::to_string(&command).expect("serialize");
            let back: Command = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, command);
        }
    }

    #[test]
    fn the_default_layer_cannot_be_deleted() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::DeleteLayer {
                layer_id: LayerId::DEFAULT,
            },
        )
        .expect_err("default layer");
        assert!(matches!(error, CoreError::DefaultLayer));
        assert!(project
            .active_level()
            .expect("level")
            .layer(LayerId::DEFAULT)
            .is_some());
    }

    #[test]
    fn a_layer_with_entities_cannot_be_deleted() {
        let mut project = empty_project();
        let layer = add_layer(&mut project, "Walls");
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        apply_command(
            &mut project,
            Command::AssignEntityToLayer {
                entity: EntitySelector::Wall(wall),
                layer_id: layer,
            },
        )
        .expect("assign wall");

        let error = apply_command(&mut project, Command::DeleteLayer { layer_id: layer })
            .expect_err("layer in use");
        assert!(matches!(error, CoreError::LayerInUse(_)));

        apply_command(
            &mut project,
            Command::AssignEntityToLayer {
                entity: EntitySelector::Wall(wall),
                layer_id: LayerId::DEFAULT,
            },
        )
        .expect("move the wall back");
        apply_command(&mut project, Command::DeleteLayer { layer_id: layer })
            .expect("now the layer is empty");
        assert!(project
            .active_level()
            .expect("level")
            .layer(layer)
            .is_none());
    }

    #[test]
    fn layer_properties_change_one_at_a_time() {
        let mut project = empty_project();
        let layer = add_layer(&mut project, "Walls");

        apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: layer,
                property: LayerProperty::Visible(false),
            },
        )
        .expect("hide");
        let level = project.active_level().expect("level");
        assert!(!level.layer(layer).expect("layer").visible);

        apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: layer,
                property: LayerProperty::Color(Some(Rgb::new(10, 20, 30))),
            },
        )
        .expect("colour");
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .layer(layer)
                .expect("layer")
                .color,
            Some(Rgb::new(10, 20, 30))
        );

        let error = apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: layer,
                property: LayerProperty::Lineweight(99.0),
            },
        )
        .expect_err("lineweight out of range");
        assert!(error.to_string().contains("lineweight"));
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .layer(layer)
                .expect("layer")
                .lineweight_mm,
            0.25,
            "a rejected change leaves the layer alone"
        );
    }

    #[test]
    fn a_layer_can_be_renamed_but_not_onto_an_existing_name() {
        let mut project = empty_project();
        let first = add_layer(&mut project, "Walls");
        let second = add_layer(&mut project, "Doors");

        apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: second,
                property: LayerProperty::Name("Openings".into()),
            },
        )
        .expect("rename");

        let error = apply_command(
            &mut project,
            Command::SetLayerProperty {
                layer_id: second,
                property: LayerProperty::Name("Walls".into()),
            },
        )
        .expect_err("duplicate");
        assert!(error.to_string().contains("already exists"));

        let level = project.active_level().expect("level");
        assert_eq!(level.layer(first).expect("layer").name, "Walls");
        assert_eq!(level.layer(second).expect("layer").name, "Openings");
    }

    #[test]
    fn assigning_an_entity_moves_it_and_its_style_copy() {
        let mut project = empty_project();
        let layer = add_layer(&mut project, "Walls");
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));

        apply_command(
            &mut project,
            Command::AssignEntityToLayer {
                entity: EntitySelector::Wall(wall),
                layer_id: layer,
            },
        )
        .expect("assign");
        let level = project.active_level().expect("level");
        let wall = level.wall(wall).expect("wall");
        assert_eq!(wall.layer_id, layer);
        assert_eq!(wall.style.layer_id, layer);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn assigning_to_a_missing_layer_or_entity_is_reported() {
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));

        let error = apply_command(
            &mut project,
            Command::AssignEntityToLayer {
                entity: EntitySelector::Wall(wall),
                layer_id: LayerId(999),
            },
        )
        .expect_err("missing layer");
        assert!(matches!(error, CoreError::LayerNotFound(_)));

        let error = apply_command(
            &mut project,
            Command::AssignEntityToLayer {
                entity: EntitySelector::Wall(WallId(999)),
                layer_id: LayerId::DEFAULT,
            },
        )
        .expect_err("missing wall");
        assert!(matches!(error, CoreError::WallNotFound(_)));
    }

    #[test]
    fn construction_guides_can_be_created_retargeted_and_deleted() {
        let mut project = empty_project();
        let applied = apply_command(
            &mut project,
            Command::CreateConstruction {
                kind: ConstructionKind::InfiniteLine {
                    point: Point2::new(0.0, 0.0),
                    direction: crate::geom::Vec2::new(1.0, 0.0),
                },
            },
        )
        .expect("create guide");
        let id = applied.construction.expect("construction id");
        assert_eq!(
            project.active_level().expect("level").construction_count(),
            1
        );

        apply_command(
            &mut project,
            Command::SetConstructionVisible { id, visible: false },
        )
        .expect("hide guide");
        assert!(
            !project
                .active_level()
                .expect("level")
                .construction_entity(id)
                .expect("guide")
                .visible
        );
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .visible_construction()
                .count(),
            0
        );

        apply_command(&mut project, Command::DeleteConstruction { id }).expect("delete guide");
        assert_eq!(
            project.active_level().expect("level").construction_count(),
            0
        );
        let error = apply_command(&mut project, Command::DeleteConstruction { id })
            .expect_err("already gone");
        assert!(matches!(error, CoreError::ConstructionNotFound(_)));
    }

    #[test]
    fn an_invalid_construction_guide_burns_no_id() {
        let mut project = empty_project();
        let before = project.next_id;
        let error = apply_command(
            &mut project,
            Command::CreateConstruction {
                kind: ConstructionKind::Circle {
                    center: Point2::new(0.0, 0.0),
                    radius: 0.0,
                },
            },
        )
        .expect_err("zero radius");
        assert!(error.to_string().contains("positive radius"));
        assert_eq!(project.next_id, before);
    }

    #[test]
    fn a_construction_guide_never_prints() {
        let mut project = empty_project();
        let applied = apply_command(
            &mut project,
            Command::CreateConstruction {
                kind: ConstructionKind::Line {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(1000.0, 0.0),
                },
            },
        )
        .expect("create guide");
        let id = applied.construction.expect("construction id");
        let guide = project
            .active_level()
            .expect("level")
            .construction_entity(id)
            .expect("guide");
        assert!(!guide.print_enabled);
    }

    #[test]
    fn adding_a_constraint_pushes_it_onto_the_active_level() {
        use crate::constraint::Constraint;
        let mut project = empty_project();
        // Need a dimension and wall for a perpendicular constraint.
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let dim = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim,
                    wall_id: wall,
                    param: 0.5,
                },
            },
        )
        .expect("add constraint");
        assert_eq!(project.active_level().expect("level").constraints.len(), 1);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn adding_an_invalid_constraint_is_rejected() {
        use crate::constraint::Constraint;
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let dim = place_horizontal(&mut project);
        let error = apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim,
                    wall_id: wall,
                    param: 1.5,
                },
            },
        )
        .expect_err("param out of range");
        assert!(error.to_string().contains("outside 0..1"));
        assert!(project
            .active_level()
            .expect("level")
            .constraints
            .is_empty());
    }

    #[test]
    fn removing_a_constraint_by_index_works() {
        use crate::constraint::Constraint;
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let dim = place_horizontal(&mut project);
        apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim,
                    wall_id: wall,
                    param: 0.5,
                },
            },
        )
        .expect("add constraint");
        apply_command(&mut project, Command::RemoveConstraint { index: 0 }).expect("remove");
        assert!(project
            .active_level()
            .expect("level")
            .constraints
            .is_empty());
        let error = apply_command(&mut project, Command::RemoveConstraint { index: 0 })
            .expect_err("out of bounds");
        assert!(error.to_string().contains("out of range"));
    }

    #[test]
    fn an_added_constraint_can_be_undone_and_redone() {
        use crate::constraint::Constraint;
        use crate::document::Document;
        let mut document = Document::new("Test plan", 1_760_000_000);
        // set up wall + dimension via commands
        let wall = document
            .apply(
                Command::AddWall {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(4000.0, 0.0),
                    thickness: 200.0,
                    height: 2800.0,
                },
                1_760_000_010,
            )
            .expect("wall")
            .wall
            .expect("wall id");
        let dim = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(3000.0, 0.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("dimension")
            .dimension
            .expect("dim id");
        document
            .apply(
                Command::AddConstraint {
                    constraint: Constraint::PerpendicularDistance {
                        dimension: dim,
                        wall_id: wall,
                        param: 0.5,
                    },
                },
                1_760_000_030,
            )
            .expect("add constraint");
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            1
        );
        assert!(document.undo(1_760_000_040));
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .constraints
            .is_empty());
        assert!(document.redo(1_760_000_050));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            1,
            "redo restores the constraint"
        );
    }

    #[test]
    fn an_added_constraint_can_be_redone() {
        use crate::constraint::Constraint;
        use crate::document::Document;
        let mut document = Document::new("Test plan", 1_760_000_000);
        let wall = document
            .apply(
                Command::AddWall {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(4000.0, 0.0),
                    thickness: 200.0,
                    height: 2800.0,
                },
                1_760_000_010,
            )
            .expect("wall")
            .wall
            .expect("wall id");
        let dim1 = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(3000.0, 0.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("dimension")
            .dimension
            .expect("dim id");
        // Add a second dimension for the second constraint
        let dim2 = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 1000.0),
                    end: Point2::new(3000.0, 1000.0),
                    offset: 500.0,
                },
                1_760_000_021,
            )
            .expect("second dimension")
            .dimension
            .expect("dim2 id");

        // Add constraints on different dimensions (each dimension can only be pinned once)
        document
            .apply(
                Command::AddConstraint {
                    constraint: Constraint::PerpendicularDistance {
                        dimension: dim1,
                        wall_id: wall,
                        param: 0.3,
                    },
                },
                1_760_000_030,
            )
            .expect("add first constraint");
        document
            .apply(
                Command::AddConstraint {
                    constraint: Constraint::PerpendicularDistance {
                        dimension: dim2,
                        wall_id: wall,
                        param: 0.7,
                    },
                },
                1_760_000_040,
            )
            .expect("add second constraint");

        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            2
        );

        // Undo both
        assert!(document.undo(1_760_000_050));
        assert!(document.undo(1_760_000_060));
        assert!(document
            .project()
            .active_level()
            .expect("level")
            .constraints
            .is_empty());

        // Redo both - order matters
        assert!(document.redo(1_760_000_070));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            1
        );
        assert!(document.redo(1_760_000_080));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            2
        );
    }

    #[test]
    fn remove_a_constraint_can_be_undone_and_redone() {
        use crate::constraint::Constraint;
        use crate::document::Document;
        let mut document = Document::new("Test plan", 1_760_000_000);
        let wall = document
            .apply(
                Command::AddWall {
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(4000.0, 0.0),
                    thickness: 200.0,
                    height: 2800.0,
                },
                1_760_000_010,
            )
            .expect("wall")
            .wall
            .expect("wall id");
        // Add two dimensions, each with its own constraint
        let dim1 = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 0.0),
                    end: Point2::new(3000.0, 0.0),
                    offset: 500.0,
                },
                1_760_000_020,
            )
            .expect("dimension")
            .dimension
            .expect("dim id");
        let dim2 = document
            .apply(
                Command::PlaceDimension {
                    kind: DimensionKind::LinearHorizontal,
                    start: Point2::new(0.0, 1000.0),
                    end: Point2::new(3000.0, 1000.0),
                    offset: 500.0,
                },
                1_760_000_021,
            )
            .expect("second dimension")
            .dimension
            .expect("dim2 id");

        // Add constraints on different dimensions
        document
            .apply(
                Command::AddConstraint {
                    constraint: Constraint::PerpendicularDistance {
                        dimension: dim1,
                        wall_id: wall,
                        param: 0.25,
                    },
                },
                1_760_000_030,
            )
            .expect("add first constraint");
        document
            .apply(
                Command::AddConstraint {
                    constraint: Constraint::PerpendicularDistance {
                        dimension: dim2,
                        wall_id: wall,
                        param: 0.75,
                    },
                },
                1_760_000_040,
            )
            .expect("add second constraint");

        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            2
        );

        // Remove first constraint (index 0)
        assert!(document
            .apply(Command::RemoveConstraint { index: 0 }, 1_760_000_050)
            .is_ok());
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            1
        );

        // Undo: constraint should be back at index 0
        assert!(document.undo(1_760_000_060));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            2
        );

        // Redo: constraint removed again
        assert!(document.redo(1_760_000_070));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .constraints
                .len(),
            1
        );
    }

    fn viewport_region() -> Bounds {
        Bounds {
            min: Point2::new(10.0, 40.0),
            max: Point2::new(150.0, 140.0),
        }
    }

    #[test]
    fn setting_the_title_block_replaces_it_and_trims_whitespace() {
        let mut project = empty_project();
        apply_command(
            &mut project,
            Command::SetTitleBlock {
                title_block: TitleBlock {
                    company: "  Acme Drafting  ".into(),
                    project_name: "  Riverside House  ".into(),
                    sheet_title: "Ground floor".into(),
                    revision: " A ".into(),
                    date: "2026-11-14".into(),
                    drawn_by: " JD ".into(),
                    sheet_number: Some(101),
                },
            },
        )
        .expect("set title block");
        let block = &project.title_block;
        assert_eq!(block.company, "Acme Drafting");
        assert_eq!(block.project_name, "Riverside House");
        assert_eq!(block.revision, "A");
        assert_eq!(block.drawn_by, "JD");
        assert_eq!(block.sheet_number, Some(101));
        assert!(project.validate().is_ok());
    }

    #[test]
    fn a_rejected_title_block_leaves_the_old_one_alone() {
        let mut project = empty_project();
        let before = project.title_block.clone();
        let error = apply_command(
            &mut project,
            Command::SetTitleBlock {
                title_block: TitleBlock {
                    revision: "WAY-TOO-LONG".into(),
                    ..TitleBlock::default()
                },
            },
        )
        .expect_err("long revision");
        assert!(error.to_string().contains("at most 8 characters"));
        assert_eq!(project.title_block, before, "the old block is untouched");

        let error = apply_command(
            &mut project,
            Command::SetTitleBlock {
                title_block: TitleBlock {
                    sheet_number: Some(0),
                    ..TitleBlock::default()
                },
            },
        )
        .expect_err("zero sheet number");
        assert!(error.to_string().contains("1 or more"));
    }

    #[test]
    fn a_set_title_block_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        document
            .apply(
                Command::SetTitleBlock {
                    title_block: TitleBlock {
                        project_name: "Riverside House".into(),
                        ..TitleBlock::default()
                    },
                },
                1_760_000_100,
            )
            .expect("set title block");
        assert_eq!(
            document.project().title_block.project_name,
            "Riverside House"
        );
        assert!(document.undo(1_760_000_200));
        assert_eq!(
            document.project().title_block,
            TitleBlock::default(),
            "undo restores the default block"
        );
        assert!(document.redo(1_760_000_300));
        assert_eq!(
            document.project().title_block.project_name,
            "Riverside House"
        );
    }

    #[test]
    fn adding_a_viewport_appends_it() {
        let mut project = empty_project();
        let level = project.active_level;
        apply_command(
            &mut project,
            Command::AddViewport {
                level,
                region: viewport_region(),
                scale_denominator: 50,
                caption: "  Ground floor unit  ".into(),
            },
        )
        .expect("add viewport");
        assert_eq!(project.viewports.len(), 1);
        assert_eq!(project.viewports[0].caption, "Ground floor unit");
        assert_eq!(project.viewports[0].level, level);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn a_viewport_bound_to_a_missing_level_is_refused() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::AddViewport {
                level: LevelId(999),
                region: viewport_region(),
                scale_denominator: 50,
                caption: String::new(),
            },
        )
        .expect_err("missing level");
        assert!(matches!(error, CoreError::LevelNotFound(_)));
        assert!(project.viewports.is_empty());
    }

    #[test]
    fn a_viewport_with_a_zero_scale_or_bad_region_is_refused() {
        let mut project = empty_project();
        let level = project.active_level;
        let error = apply_command(
            &mut project,
            Command::AddViewport {
                level,
                region: viewport_region(),
                scale_denominator: 0,
                caption: String::new(),
            },
        )
        .expect_err("zero scale");
        assert!(error.to_string().contains("positive scale"));

        let flat = Bounds {
            min: Point2::new(10.0, 10.0),
            max: Point2::new(10.0, 100.0),
        };
        let error = apply_command(
            &mut project,
            Command::AddViewport {
                level,
                region: flat,
                scale_denominator: 50,
                caption: String::new(),
            },
        )
        .expect_err("flat region");
        assert!(error.to_string().contains("region with an area"));

        let off_sheet = Bounds {
            min: Point2::new(0.0, 0.0),
            max: Point2::new(5000.0, 5000.0),
        };
        let error = apply_command(
            &mut project,
            Command::AddViewport {
                level,
                region: off_sheet,
                scale_denominator: 50,
                caption: String::new(),
            },
        )
        .expect_err("region off the sheet");
        assert!(error.to_string().contains("lie on the sheet"));
        assert!(project.viewports.is_empty());
    }

    #[test]
    fn removing_a_viewport_by_index_works_and_is_bounds_checked() {
        let mut project = empty_project();
        let level = project.active_level;
        for _ in 0..2 {
            apply_command(
                &mut project,
                Command::AddViewport {
                    level,
                    region: viewport_region(),
                    scale_denominator: 50,
                    caption: String::new(),
                },
            )
            .expect("add viewport");
        }
        apply_command(&mut project, Command::RemoveViewport { index: 0 }).expect("remove");
        assert_eq!(project.viewports.len(), 1);
        let error = apply_command(&mut project, Command::RemoveViewport { index: 5 })
            .expect_err("out of bounds");
        assert!(error.to_string().contains("out of range"));
    }

    #[test]
    fn an_added_viewport_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        let level = document.project().active_level;
        document
            .apply(
                Command::AddViewport {
                    level,
                    region: viewport_region(),
                    scale_denominator: 50,
                    caption: "Unit A".into(),
                },
                1_760_000_100,
            )
            .expect("add viewport");
        assert_eq!(document.project().viewports.len(), 1);
        assert!(document.undo(1_760_000_200));
        assert!(document.project().viewports.is_empty());
        assert!(document.redo(1_760_000_300));
        assert_eq!(document.project().viewports.len(), 1);
    }

    #[test]
    fn the_sheet_commands_round_trip_through_json() {
        let commands = [
            Command::SetTitleBlock {
                title_block: TitleBlock {
                    company: "Acme".into(),
                    revision: "B".into(),
                    sheet_number: Some(101),
                    ..TitleBlock::default()
                },
            },
            Command::AddViewport {
                level: LevelId(1),
                region: Bounds {
                    min: Point2::new(10.0, 40.0),
                    max: Point2::new(150.0, 140.0),
                },
                scale_denominator: 50,
                caption: "Unit A".into(),
            },
            Command::RemoveViewport { index: 2 },
        ];
        for command in commands {
            let json = serde_json::to_string(&command).expect("serialize");
            let back: Command = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, command);
        }
    }

    fn block_def() -> BlockDef {
        BlockDef::new(BlockId(1), "Door").add_entity(crate::block::BlockEntity::Wall(
            crate::wall::Wall::new(
                WallId(1),
                Point2::new(0.0, 0.0),
                Point2::new(900.0, 0.0),
                100.0,
                2100.0,
            ),
        ))
    }

    #[test]
    fn add_block_def_pushes_onto_the_active_level() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() })
            .expect("add block def");
        assert_eq!(project.active_level().expect("level").block_defs.len(), 1);
        let def = project
            .active_level()
            .expect("level")
            .block_def(BlockId(1))
            .expect("def");
        assert_eq!(def.name, "Door");
        assert_eq!(def.entities.len(), 1);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn add_block_def_with_blank_name_is_rejected() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::AddBlockDef {
                block: BlockDef::new(BlockId(1), "   "),
            },
        )
        .expect_err("blank name");
        assert!(error.to_string().contains("a block needs a name"));
        assert!(project.active_level().expect("level").block_defs.is_empty());
    }

    #[test]
    fn add_block_def_duplicate_name_is_rejected() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() })
            .expect("first def");
        let error = apply_command(
            &mut project,
            Command::AddBlockDef {
                block: BlockDef::new(BlockId(2), "  DOOR  "),
            },
        )
        .expect_err("duplicate name");
        assert!(error.to_string().contains("already exists"));
        assert_eq!(
            project.active_level().expect("level").block_defs.len(),
            1,
            "the duplicate is not stored"
        );
        // Adding an instance makes the def ineligible for removal.
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect("add instance");
        let error = apply_command(
            &mut project,
            Command::RemoveBlockDef {
                block_id: BlockId(1),
            },
        )
        .expect_err("def in use");
        assert!(error.to_string().contains("still instanced"));
        assert_eq!(
            project.active_level().expect("level").block_defs.len(),
            1,
            "the def survives a rejected removal"
        );
    }

    #[test]
    fn remove_block_def_removes_it_when_unused() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::RemoveBlockDef {
                block_id: BlockId(1),
            },
        )
        .expect("remove def");
        assert!(project.active_level().expect("level").block_defs.is_empty());
        let error = apply_command(
            &mut project,
            Command::RemoveBlockDef {
                block_id: BlockId(1),
            },
        )
        .expect_err("already gone");
        assert!(matches!(error, CoreError::BlockDefNotFound(_)));
    }

    #[test]
    fn add_block_instance_on_missing_block_is_rejected() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(99),
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect_err("missing block");
        assert!(matches!(error, CoreError::BlockDefNotFound(_)));
        assert!(project
            .active_level()
            .expect("level")
            .block_instances
            .is_empty());
    }

    #[test]
    fn add_block_instance_happy_path() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(2500.0, 1200.0),
            },
        )
        .expect("add instance");
        let level = project.active_level().expect("level");
        assert_eq!(level.block_instances.len(), 1);
        let instance = &level.block_instances[0];
        assert_eq!(instance.block_id, BlockId(1));
        assert_eq!(instance.param, Point2::new(2500.0, 1200.0));
        assert_eq!(instance.rotation, 0.0);
        assert!(!instance.flipped);
    }

    #[test]
    fn remove_block_instance_empties_all_instances_of_the_def() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect("first instance");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(300.0, 400.0),
            },
        )
        .expect("second instance");
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .block_instances_of_def(BlockId(1))
                .len(),
            2
        );
        apply_command(
            &mut project,
            Command::RemoveBlockInstance {
                block_id: BlockId(1),
            },
        )
        .expect("remove instances");
        assert_eq!(
            project.active_level().expect("level").block_instances.len(),
            0,
            "all instances of the def go"
        );
    }

    #[test]
    fn a_block_instance_can_be_deleted_by_id() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect("first instance");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(300.0, 400.0),
            },
        )
        .expect("second instance");
        let ids: Vec<BlockId> = project
            .active_level()
            .expect("level")
            .block_instances
            .iter()
            .map(|instance| instance.id)
            .collect();
        assert_eq!(ids.len(), 2);
        let (gone, kept) = (ids[0], ids[1]);

        apply_command(
            &mut project,
            Command::DeleteBlockInstance {
                block_instance_id: gone,
            },
        )
        .expect("delete one instance");

        let level = project.active_level().expect("level");
        assert!(
            level.block_instance(gone).is_none(),
            "only the targeted instance goes"
        );
        assert!(
            level.block_instance(kept).is_some(),
            "the other instance survives"
        );
        assert!(project.validate().is_ok());
    }

    #[test]
    fn deleting_a_missing_block_instance_reports_it_gone() {
        let mut project = empty_project();
        let missing = BlockId(999);
        let error = apply_command(
            &mut project,
            Command::DeleteBlockInstance {
                block_instance_id: missing,
            },
        )
        .expect_err("no such instance");
        assert!(
            matches!(error, CoreError::BlockInstanceNotFound(gone) if gone == missing),
            "the error names the missing instance"
        );
    }

    /// Place the test definition and one instance, returning the instance id
    /// the command gave it.
    fn place_block_instance(project: &mut Project) -> BlockId {
        apply_command(project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect("add instance");
        project
            .active_level()
            .expect("level")
            .block_instances
            .first()
            .expect("instance")
            .id
    }

    fn instance_of(project: &Project, id: BlockId) -> &BlockInstance {
        project
            .active_level()
            .expect("level")
            .block_instance(id)
            .expect("instance")
    }

    #[test]
    fn a_block_instance_can_be_moved() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::MoveBlockInstance {
                block_instance_id: id,
                position: Point2::new(2500.0, 1200.0),
            },
        )
        .expect("move instance");
        assert_eq!(instance_of(&project, id).param, Point2::new(2500.0, 1200.0));
        assert!(project.validate().is_ok());
    }

    #[test]
    fn a_block_instance_position_must_be_finite() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = apply_command(
                &mut project,
                Command::MoveBlockInstance {
                    block_instance_id: id,
                    position: Point2::new(bad, 0.0),
                },
            )
            .expect_err("not finite");
            assert!(error.to_string().contains("finite position"));
        }
        assert_eq!(
            instance_of(&project, id).param,
            Point2::new(100.0, 200.0),
            "a rejected move leaves the instance alone"
        );
    }

    #[test]
    fn a_block_instance_can_be_rotated() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::RotateBlockInstance {
                block_instance_id: id,
                rotation: 1.25,
            },
        )
        .expect("rotate instance");
        assert_eq!(instance_of(&project, id).rotation, 1.25);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn a_block_instance_rotation_must_be_finite() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = apply_command(
                &mut project,
                Command::RotateBlockInstance {
                    block_instance_id: id,
                    rotation: bad,
                },
            )
            .expect_err("not finite");
            assert!(error.to_string().contains("finite rotation"));
        }
        assert_eq!(
            instance_of(&project, id).rotation,
            0.0,
            "a rejected rotation leaves the instance alone"
        );
    }

    #[test]
    fn a_block_instance_can_be_flipped() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::FlipBlockInstance {
                block_instance_id: id,
            },
        )
        .expect("flip instance");
        assert!(instance_of(&project, id).flipped);
        apply_command(
            &mut project,
            Command::FlipBlockInstance {
                block_instance_id: id,
            },
        )
        .expect("flip back");
        assert!(!instance_of(&project, id).flipped);
    }

    #[test]
    fn editing_a_missing_block_instance_reports_it_gone() {
        let mut project = empty_project();
        let missing = BlockId(999);
        let error = apply_command(
            &mut project,
            Command::MoveBlockInstance {
                block_instance_id: missing,
                position: Point2::new(100.0, 200.0),
            },
        )
        .expect_err("no such instance");
        assert!(
            matches!(error, CoreError::BlockInstanceNotFound(gone) if gone == missing),
            "the error names the missing instance"
        );

        let error = apply_command(
            &mut project,
            Command::RotateBlockInstance {
                block_instance_id: missing,
                rotation: 0.5,
            },
        )
        .expect_err("no such instance");
        assert!(matches!(error, CoreError::BlockInstanceNotFound(_)));

        let error = apply_command(
            &mut project,
            Command::FlipBlockInstance {
                block_instance_id: missing,
            },
        )
        .expect_err("no such instance");
        assert!(matches!(error, CoreError::BlockInstanceNotFound(_)));
    }

    #[test]
    fn the_block_instance_edits_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        document
            .apply(Command::AddBlockDef { block: block_def() }, 1_760_000_100)
            .expect("add block def");
        document
            .apply(
                Command::AddBlockInstance {
                    block_id: BlockId(1),
                    position: Point2::new(100.0, 200.0),
                },
                1_760_000_200,
            )
            .expect("add instance");
        let id = document
            .project()
            .active_level()
            .expect("level")
            .block_instances
            .first()
            .expect("instance")
            .id;

        document
            .apply(
                Command::MoveBlockInstance {
                    block_instance_id: id,
                    position: Point2::new(900.0, 800.0),
                },
                1_760_000_300,
            )
            .expect("move instance");
        document
            .apply(
                Command::RotateBlockInstance {
                    block_instance_id: id,
                    rotation: 1.5,
                },
                1_760_000_400,
            )
            .expect("rotate instance");
        document
            .apply(
                Command::FlipBlockInstance {
                    block_instance_id: id,
                },
                1_760_000_500,
            )
            .expect("flip instance");
        let edited = instance_of(document.project(), id);
        assert_eq!(edited.param, Point2::new(900.0, 800.0));
        assert_eq!(edited.rotation, 1.5);
        assert!(edited.flipped);

        assert!(document.undo(1_760_000_600));
        assert!(
            !instance_of(document.project(), id).flipped,
            "undo removes the flip"
        );
        assert!(document.undo(1_760_000_700));
        assert_eq!(
            instance_of(document.project(), id).rotation,
            0.0,
            "undo removes the rotation"
        );
        assert!(document.undo(1_760_000_800));
        assert_eq!(
            instance_of(document.project(), id).param,
            Point2::new(100.0, 200.0),
            "undo removes the move"
        );

        assert!(document.redo(1_760_000_900));
        assert_eq!(
            instance_of(document.project(), id).param,
            Point2::new(900.0, 800.0)
        );
        assert!(document.redo(1_760_001_000));
        assert_eq!(instance_of(document.project(), id).rotation, 1.5);
        assert!(document.redo(1_760_001_100));
        assert!(
            instance_of(document.project(), id).flipped,
            "redo restores the flip"
        );
    }

    #[test]
    fn an_added_block_def_can_be_undone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        document
            .apply(Command::AddBlockDef { block: block_def() }, 1_760_000_100)
            .expect("add block def");
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .block_defs
                .len(),
            1
        );
        assert!(document.undo(1_760_000_200));
        assert!(
            document
                .project()
                .active_level()
                .expect("level")
                .block_defs
                .is_empty(),
            "undo removes the def"
        );
        assert!(document.redo(1_760_000_300));
        assert_eq!(
            document
                .project()
                .active_level()
                .expect("level")
                .block_defs
                .len(),
            1,
            "redo restores the def"
        );
    }

    #[test]
    fn block_commands_round_trip_through_json() {
        let commands = [
            Command::AddBlockDef { block: block_def() },
            Command::RemoveBlockDef {
                block_id: BlockId(1),
            },
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(100.0, 200.0),
            },
            Command::RemoveBlockInstance {
                block_id: BlockId(1),
            },
            Command::DeleteBlockInstance {
                block_instance_id: BlockId(4),
            },
            Command::MoveBlockInstance {
                block_instance_id: BlockId(4),
                position: Point2::new(300.0, 400.0),
            },
            Command::RotateBlockInstance {
                block_instance_id: BlockId(4),
                rotation: -0.75,
            },
            Command::FlipBlockInstance {
                block_instance_id: BlockId(4),
            },
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    1, "width", 900.0, 600.0, 1200.0, 50.0,
                ),
            },
            Command::RemoveBlockParameter {
                block_id: BlockId(1),
                parameter_id: 1,
            },
            Command::SetInstanceParameter {
                block_instance_id: BlockId(4),
                parameter_id: 1,
                value: 950.0,
            },
        ];
        for command in commands {
            let json = serde_json::to_string(&command).expect("serialize");
            let back: Command = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, command);
        }
    }

    // T-228 P1: core parameter model tests

    fn width_parameter() -> crate::block::BlockParameter {
        crate::block::BlockParameter::linear(1, "width", 900.0, 600.0, 1200.0, 50.0)
    }

    #[test]
    fn add_block_parameter_appends_and_fills_instance_values() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("add parameter");
        let level = project.active_level().expect("level");
        let definition = level.block_def(BlockId(1)).expect("def");
        assert_eq!(definition.parameters.len(), 1);
        assert_eq!(definition.parameters[0].name, "width");
        assert_eq!(
            definition.parameters[0].kind,
            crate::block::ParameterKind::Linear
        );
        let instance = level.block_instance(id).expect("instance");
        assert_eq!(instance.parameter_values, vec![900.0]);
        assert!(project.validate().is_ok());
    }

    #[test]
    fn add_block_parameter_rejects_duplicate_names() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("first parameter");
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    2, " WIDTH ", 800.0, 600.0, 1200.0, 50.0,
                ),
            },
        )
        .expect_err("duplicate name, different case");
        assert!(error.to_string().contains("already exists"));
        assert_eq!(
            project
                .active_level()
                .expect("level")
                .block_def(BlockId(1))
                .expect("def")
                .parameters
                .len(),
            1,
            "the duplicate is not stored"
        );
    }

    #[test]
    fn add_block_parameter_rejects_duplicate_ids() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("first parameter");
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    1, "height", 2100.0, 1000.0, 3000.0, 50.0,
                ),
            },
        )
        .expect_err("same id, new name");
        assert!(error.to_string().contains("already exists"));
    }

    #[test]
    fn add_block_parameter_rejects_an_invalid_parameter() {
        let mut project = empty_project();
        apply_command(&mut project, Command::AddBlockDef { block: block_def() }).expect("add def");
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    1, "width", 900.0, 600.0, 1200.0, 0.0,
                ),
            },
        )
        .expect_err("zero step");
        assert!(error.to_string().contains("step"));
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    1, "width", 900.0, 1200.0, 600.0, 50.0,
                ),
            },
        )
        .expect_err("min above max");
        assert!(error.to_string().contains("max"));
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    1, "   ", 900.0, 600.0, 1200.0, 50.0,
                ),
            },
        )
        .expect_err("blank name");
        assert!(error.to_string().contains("needs a name"));
        assert!(
            project
                .active_level()
                .expect("level")
                .block_def(BlockId(1))
                .expect("def")
                .parameters
                .is_empty(),
            "nothing invalid was stored"
        );
    }

    #[test]
    fn add_block_parameter_on_missing_block_is_rejected() {
        let mut project = empty_project();
        let error = apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(99),
                parameter: width_parameter(),
            },
        )
        .expect_err("missing block");
        assert!(matches!(error, CoreError::BlockDefNotFound(_)));
    }

    #[test]
    fn remove_block_parameter_drops_the_value_slot() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("add parameter");
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: crate::block::BlockParameter::linear(
                    2, "height", 2100.0, 1000.0, 3000.0, 50.0,
                ),
            },
        )
        .expect("add second parameter");
        apply_command(
            &mut project,
            Command::RemoveBlockParameter {
                block_id: BlockId(1),
                parameter_id: 1,
            },
        )
        .expect("remove first parameter");
        let level = project.active_level().expect("level");
        let definition = level.block_def(BlockId(1)).expect("def");
        assert_eq!(definition.parameters.len(), 1);
        assert_eq!(definition.parameters[0].name, "height");
        let instance = level.block_instance(id).expect("instance");
        assert_eq!(
            instance.parameter_values,
            vec![2100.0],
            "the value slot follows the parameter out"
        );
        assert!(project.validate().is_ok());

        let error = apply_command(
            &mut project,
            Command::RemoveBlockParameter {
                block_id: BlockId(1),
                parameter_id: 1,
            },
        )
        .expect_err("already gone");
        assert!(error.to_string().contains("no parameter"));
    }

    #[test]
    fn set_instance_parameter_updates_only_that_instance() {
        let mut project = empty_project();
        let first = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("add parameter");
        apply_command(
            &mut project,
            Command::AddBlockInstance {
                block_id: BlockId(1),
                position: Point2::new(500.0, 600.0),
            },
        )
        .expect("second instance");
        let second = project
            .active_level()
            .expect("level")
            .block_instances
            .iter()
            .find(|instance| instance.id != first)
            .expect("second instance")
            .id;

        apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: first,
                parameter_id: 1,
                value: 1000.0,
            },
        )
        .expect("set value");
        let level = project.active_level().expect("level");
        assert_eq!(
            level.block_instance(first).expect("first").parameter_values,
            vec![1000.0]
        );
        assert_eq!(
            level
                .block_instance(second)
                .expect("second")
                .parameter_values,
            vec![900.0],
            "the other instance keeps its own value"
        );
        assert!(project.validate().is_ok());
    }

    #[test]
    fn set_instance_parameter_rejects_bad_values() {
        let mut project = empty_project();
        let id = place_block_instance(&mut project);
        apply_command(
            &mut project,
            Command::AddBlockParameter {
                block_id: BlockId(1),
                parameter: width_parameter(),
            },
        )
        .expect("add parameter");

        let error = apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: id,
                parameter_id: 1,
                value: 1300.0,
            },
        )
        .expect_err("above max");
        assert!(error.to_string().contains("between"));

        let error = apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: id,
                parameter_id: 1,
                value: 550.0,
            },
        )
        .expect_err("below min");
        assert!(error.to_string().contains("between"));

        let error = apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: id,
                parameter_id: 1,
                value: 975.0,
            },
        )
        .expect_err("off the 50 mm step grid");
        assert!(error.to_string().contains("step grid"));

        let error = apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: id,
                parameter_id: 99,
                value: 900.0,
            },
        )
        .expect_err("unknown parameter");
        assert!(error.to_string().contains("no parameter"));

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = apply_command(
                &mut project,
                Command::SetInstanceParameter {
                    block_instance_id: id,
                    parameter_id: 1,
                    value: bad,
                },
            )
            .expect_err("not finite");
            assert!(error.to_string().contains("finite"));
        }

        let error = apply_command(
            &mut project,
            Command::SetInstanceParameter {
                block_instance_id: BlockId(999),
                parameter_id: 1,
                value: 900.0,
            },
        )
        .expect_err("missing instance");
        assert!(matches!(error, CoreError::BlockInstanceNotFound(_)));

        assert_eq!(
            project
                .active_level()
                .expect("level")
                .block_instance(id)
                .expect("instance")
                .parameter_values,
            vec![900.0],
            "every rejected set leaves the value alone"
        );
    }

    #[test]
    fn a_parameter_value_edit_can_be_undone_and_redone() {
        use crate::document::Document;

        let mut document = Document::new("Test plan", 1_760_000_000);
        document
            .apply(Command::AddBlockDef { block: block_def() }, 1_760_000_100)
            .expect("add block def");
        document
            .apply(
                Command::AddBlockParameter {
                    block_id: BlockId(1),
                    parameter: width_parameter(),
                },
                1_760_000_150,
            )
            .expect("add parameter");
        document
            .apply(
                Command::AddBlockInstance {
                    block_id: BlockId(1),
                    position: Point2::new(100.0, 200.0),
                },
                1_760_000_200,
            )
            .expect("add instance");
        let id = document
            .project()
            .active_level()
            .expect("level")
            .block_instances
            .first()
            .expect("instance")
            .id;

        document
            .apply(
                Command::SetInstanceParameter {
                    block_instance_id: id,
                    parameter_id: 1,
                    value: 1100.0,
                },
                1_760_000_300,
            )
            .expect("set value");
        assert_eq!(
            instance_of(document.project(), id).parameter_values,
            vec![1100.0]
        );

        assert!(document.undo(1_760_000_400));
        assert_eq!(
            instance_of(document.project(), id).parameter_values,
            vec![900.0],
            "undo restores the default"
        );
        assert!(document.redo(1_760_000_500));
        assert_eq!(
            instance_of(document.project(), id).parameter_values,
            vec![1100.0],
            "redo restores the edit"
        );
    }

    // T-101: PerpendicularDistance Constraint Tests

    #[test]
    fn wall_move_updates_anchored_dimension_start() {
        // AC-001: Given a wall from (0,0) to (3000,0) and a dimension anchored at 0.5
        // When the wall is moved to (1000,0)-(4000,0)
        // Then the dimension's start point moves to (2000,0) [0.5 along new wall]
        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (3000.0, 0.0));
        let dim_id = place_horizontal(&mut project);

        // Anchor the dimension's start to the wall at param 0.5
        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id: dim_id,
                anchor: Some(DimensionAnchor::anchored(wall, 0.5, false)),
            },
        )
        .expect("anchor start");

        // Record the initial position
        let level = project.active_level().expect("level");
        let dim_before = level.dimension(dim_id).expect("dimension");
        assert_eq!(
            dim_before.effective_start(Some(level)),
            Point2::new(1500.0, 0.0)
        );

        // Move the wall - this should auto-solve constraints
        apply_command(
            &mut project,
            Command::MoveWall {
                id: wall,
                start: Point2::new(1000.0, 0.0),
                end: Point2::new(4000.0, 0.0),
            },
        )
        .expect("move wall");

        // Verify the dimension's start point moved to 0.5 along the new wall
        let level = project.active_level().expect("level");
        let dim_after = level.dimension(dim_id).expect("dimension");
        assert_eq!(
            dim_after.effective_start(Some(level)),
            Point2::new(2500.0, 0.0),
            "dimension start should move to 0.5 along new wall position"
        );
    }

    #[test]
    fn perpendicular_distance_constraint_round_trips_through_json() {
        use crate::constraint::Constraint;

        // Test with a valid constraint
        let constraint = Constraint::PerpendicularDistance {
            dimension: DimensionId(3),
            wall_id: WallId(2),
            param: 0.75,
        };

        let json = serde_json::to_string(&constraint).expect("serialize");
        let back: Constraint = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, constraint, "constraint should round-trip");

        // Test edge cases
        let constraint_min = Constraint::PerpendicularDistance {
            dimension: DimensionId(1),
            wall_id: WallId(1),
            param: 0.0,
        };
        let json = serde_json::to_string(&constraint_min).expect("serialize param 0");
        let back: Constraint = serde_json::from_str(&json).expect("deserialize param 0");
        assert_eq!(back, constraint_min, "param 0 should round-trip");

        let constraint_max = Constraint::PerpendicularDistance {
            dimension: DimensionId(1),
            wall_id: WallId(1),
            param: 1.0,
        };
        let json = serde_json::to_string(&constraint_max).expect("serialize param 1");
        let back: Constraint = serde_json::from_str(&json).expect("deserialize param 1");
        assert_eq!(back, constraint_max, "param 1 should round-trip");
    }

    #[test]
    fn delete_wall_cascades_constraint_and_anchor_removal() {
        use crate::constraint::Constraint;

        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));
        let dim_id = place_horizontal(&mut project);

        // Add a constraint on this wall
        apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim_id,
                    wall_id: wall,
                    param: 0.5,
                },
            },
        )
        .expect("add constraint");

        // Anchor the dimension to the wall
        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id: dim_id,
                anchor: Some(DimensionAnchor::anchored(wall, 0.25, false)),
            },
        )
        .expect("anchor dimension");

        // Verify pre-condition: wall, constraint, and anchor exist
        let level = project.active_level().expect("level");
        assert!(level.wall(wall).is_some(), "wall should exist");
        assert_eq!(level.constraints.len(), 1, "constraint should exist");
        let dim = level.dimension(dim_id).expect("dimension");
        assert!(
            dim.start_anchor.is_some(),
            "dimension should have start anchor"
        );
        assert_eq!(
            dim.start_anchor.unwrap().wall_id(),
            Some(wall),
            "anchor should be on this wall"
        );

        // Delete the wall
        apply_command(&mut project, Command::DeleteWall { id: wall }).expect("delete wall");

        // Verify cascade delete: wall gone, constraint gone, anchor cleared
        let level = project.active_level().expect("level");
        assert!(level.wall(wall).is_none(), "wall should be deleted");
        assert!(
            level.constraints.is_empty(),
            "constraint should be cascade-deleted"
        );
        let dim = level.dimension(dim_id).expect("dimension");
        // Anchor should be cleared (reverted to Free)
        assert!(
            dim.start_anchor.is_none() || dim.start_anchor.unwrap().wall_id().is_none(),
            "anchor should be cleared when wall is deleted"
        );
    }

    // AC-011 extension: multiple dimensions with anchors on same wall
    #[test]
    fn deleting_wall_clears_anchors_on_all_affected_dimensions() {
        use crate::constraint::Constraint;

        let mut project = empty_project();
        let wall = add(&mut project, (0.0, 0.0), (4000.0, 0.0));

        // Place two dimensions
        let dim_id1 = place_horizontal(&mut project);
        let dim_id2 = place_horizontal(&mut project);

        // Anchor both dimensions to the same wall
        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id: dim_id1,
                anchor: Some(DimensionAnchor::anchored(wall, 0.25, false)),
            },
        )
        .expect("anchor dim1 start");
        apply_command(
            &mut project,
            Command::SetDimensionEndAnchor {
                id: dim_id1,
                anchor: Some(DimensionAnchor::anchored(wall, 0.75, false)),
            },
        )
        .expect("anchor dim1 end");

        apply_command(
            &mut project,
            Command::SetDimensionStartAnchor {
                id: dim_id2,
                anchor: Some(DimensionAnchor::anchored(wall, 0.5, false)),
            },
        )
        .expect("anchor dim2 start");
        apply_command(
            &mut project,
            Command::SetDimensionEndAnchor {
                id: dim_id2,
                anchor: Some(DimensionAnchor::anchored(wall, 0.6, false)),
            },
        )
        .expect("anchor dim2 end");

        // Add constraints on both dimensions referencing the wall
        apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim_id1,
                    wall_id: wall,
                    param: 0.3,
                },
            },
        )
        .expect("add constraint to dim1");
        apply_command(
            &mut project,
            Command::AddConstraint {
                constraint: Constraint::PerpendicularDistance {
                    dimension: dim_id2,
                    wall_id: wall,
                    param: 0.4,
                },
            },
        )
        .expect("add constraint to dim2");

        // Delete the wall
        apply_command(&mut project, Command::DeleteWall { id: wall }).expect("delete wall");

        // Verify all anchors on both dimensions are cleared
        let level = project.active_level().expect("level");
        assert!(level.wall(wall).is_none(), "wall should be deleted");
        assert_eq!(
            level.constraints.len(),
            0,
            "all constraints should be removed"
        );

        let dim1 = level.dimension(dim_id1).expect("dim1");
        assert!(
            dim1.start_anchor.is_none() || dim1.start_anchor.unwrap().wall_id().is_none(),
            "dim1 start anchor should be cleared"
        );
        assert!(
            dim1.end_anchor.is_none() || dim1.end_anchor.unwrap().wall_id().is_none(),
            "dim1 end anchor should be cleared"
        );

        let dim2 = level.dimension(dim_id2).expect("dim2");
        assert!(
            dim2.start_anchor.is_none() || dim2.start_anchor.unwrap().wall_id().is_none(),
            "dim2 start anchor should be cleared"
        );
        assert!(
            dim2.end_anchor.is_none() || dim2.end_anchor.unwrap().wall_id().is_none(),
            "dim2 end anchor should be cleared"
        );
    }
}
