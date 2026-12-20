//! A storey: a named elevation holding its own walls, openings and dimensions.
//!
//! v0.1.0 edits one storey at a time, but the file format already holds a
//! list, so multi-storey work is a UI milestone rather than a format change.

use serde::{Deserialize, Serialize};

use crate::block::{BlockDef, BlockId, BlockInstance};
use crate::constraint::Constraint;
use crate::construction::ConstructionEntity;
use crate::dimension::Dimension;
use crate::error::CoreError;
use crate::geom::{Bounds, Point2};
use crate::ids::{
    ConstructionId, DimensionId, LabelId, LayerGroupId, LayerId, LevelId, OpeningId, WallId,
};
use crate::label::PlanLabel;
use crate::layer::{EntitySelector, EntityStyle, Layer, LayerGroup, LayerSnapshot, LayerState};
use crate::opening::Opening;
use crate::wall::Wall;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub id: LevelId,
    pub name: String,
    /// Floor level in millimetres above the project datum.
    pub elevation: f64,
    /// Layer table for this storey. Always contains
    /// [`LayerId::DEFAULT`](crate::ids::LayerId::DEFAULT).
    #[serde(default)]
    pub layers: Vec<Layer>,
    pub walls: Vec<Wall>,
    pub openings: Vec<Opening>,
    /// Annotation drawn over the plan. `serde(default)` keeps files written
    /// before dimensions existed readable.
    #[serde(default)]
    pub dimensions: Vec<Dimension>,
    /// Free text annotations drawn over the plan.
    #[serde(default)]
    pub labels: Vec<PlanLabel>,
    /// Non-printing guides used for snapping and alignment.
    #[serde(default)]
    pub construction: Vec<ConstructionEntity>,
    /// Rules that keep an anchored dimension true to the walls it measures.
    /// `serde(default)` keeps files written before constraints existed
    /// readable.
    #[serde(default)]
    pub constraints: Vec<Constraint>,
    /// Named groups of entities that can be instanced on this level.
    /// `serde(default)` keeps files written before blocks existed readable.
    #[serde(default)]
    pub block_defs: Vec<BlockDef>,
    /// Placements of block definitions on this level.
    /// `serde(default)` keeps files written before blocks existed readable.
    #[serde(default)]
    pub block_instances: Vec<BlockInstance>,
    /// Named groups of layers for organizational purposes.
    /// `serde(default)` keeps files written before groups existed readable.
    #[serde(default)]
    pub layer_groups: Vec<LayerGroup>,
    /// User-saved named layer states (configurations of layer properties).
    /// `serde(default)` keeps files written before states existed readable.
    #[serde(default)]
    pub layer_states: Vec<LayerState>,
    /// Display order for layer groups. Groups not listed render after, in
    /// table order.
    #[serde(default)]
    pub layer_group_order: Vec<LayerGroupId>,
}

impl Level {
    pub fn new(id: LevelId, name: impl Into<String>, elevation: f64) -> Self {
        Self {
            id,
            name: name.into(),
            elevation,
            layers: vec![Layer::default_layer()],
            walls: Vec::new(),
            openings: Vec::new(),
            dimensions: Vec::new(),
            labels: Vec::new(),
            construction: Vec::new(),
            constraints: Vec::new(),
            block_defs: Vec::new(),
            block_instances: Vec::new(),
            layer_groups: Vec::new(),
            layer_states: Vec::new(),
            layer_group_order: Vec::new(),
        }
    }

    pub fn wall(&self, id: WallId) -> Option<&Wall> {
        self.walls.iter().find(|w| w.id == id)
    }

    pub fn wall_mut(&mut self, id: WallId) -> Option<&mut Wall> {
        self.walls.iter_mut().find(|w| w.id == id)
    }

    pub fn opening(&self, id: OpeningId) -> Option<&Opening> {
        self.openings.iter().find(|o| o.id == id)
    }

    pub fn opening_mut(&mut self, id: OpeningId) -> Option<&mut Opening> {
        self.openings.iter_mut().find(|o| o.id == id)
    }

    pub fn dimension(&self, id: DimensionId) -> Option<&Dimension> {
        self.dimensions.iter().find(|d| d.id == id)
    }

    pub fn dimension_mut(&mut self, id: DimensionId) -> Option<&mut Dimension> {
        self.dimensions.iter_mut().find(|d| d.id == id)
    }

    pub fn label(&self, id: LabelId) -> Option<&PlanLabel> {
        self.labels.iter().find(|l| l.id == id)
    }

    pub fn label_mut(&mut self, id: LabelId) -> Option<&mut PlanLabel> {
        self.labels.iter_mut().find(|l| l.id == id)
    }

    pub fn layer(&self, id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    pub fn layer_mut(&mut self, id: LayerId) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|layer| layer.id == id)
    }

    /// Layer by name, ignoring case. Names are unique within a level.
    pub fn layer_by_name(&self, name: &str) -> Option<&Layer> {
        self.layers
            .iter()
            .find(|layer| layer.name.eq_ignore_ascii_case(name.trim()))
    }

    /// The layer an entity sits on, if both the entity and its layer exist.
    pub fn layer_of(&self, entity: EntitySelector) -> Option<&Layer> {
        self.layer(self.entity_layer(entity)?)
    }

    /// The layer id recorded on an entity, whatever its kind.
    pub fn entity_layer(&self, entity: EntitySelector) -> Option<LayerId> {
        match entity {
            EntitySelector::Wall(id) => self.wall(id).map(|wall| wall.layer_id),
            EntitySelector::Opening(id) => self.opening(id).map(|opening| opening.layer_id),
            EntitySelector::Dimension(id) => self.dimension(id).map(|dimension| dimension.layer_id),
            EntitySelector::Label(id) => self.label(id).map(|label| label.layer_id),
        }
    }

    /// The style of an entity, whatever its kind.
    pub fn entity_style(&self, entity: EntitySelector) -> Option<&EntityStyle> {
        match entity {
            EntitySelector::Wall(id) => self.wall(id).map(|wall| &wall.style),
            EntitySelector::Opening(id) => self.opening(id).map(|opening| &opening.style),
            EntitySelector::Dimension(id) => self.dimension(id).map(|dimension| &dimension.style),
            EntitySelector::Label(id) => self.label(id).map(|label| &label.style),
        }
    }

    /// Move an entity onto `layer_id`, keeping its style mirror in step.
    /// Returns false when the entity does not exist.
    pub fn set_entity_layer(&mut self, entity: EntitySelector, layer_id: LayerId) -> bool {
        let (layer, style_layer) = match entity {
            EntitySelector::Wall(id) => match self.wall_mut(id) {
                Some(wall) => (&mut wall.layer_id, &mut wall.style.layer_id),
                None => return false,
            },
            EntitySelector::Opening(id) => match self.opening_mut(id) {
                Some(opening) => (&mut opening.layer_id, &mut opening.style.layer_id),
                None => return false,
            },
            EntitySelector::Dimension(id) => match self.dimension_mut(id) {
                Some(dimension) => (&mut dimension.layer_id, &mut dimension.style.layer_id),
                None => return false,
            },
            EntitySelector::Label(id) => match self.label_mut(id) {
                Some(label) => (&mut label.layer_id, &mut label.style.layer_id),
                None => return false,
            },
        };
        *layer = layer_id;
        *style_layer = layer_id;
        true
    }

    /// How many walls, openings, dimensions and labels sit on a layer.
    pub fn entity_count_on_layer(&self, layer_id: LayerId) -> usize {
        self.walls.iter().filter(|w| w.layer_id == layer_id).count()
            + self
                .openings
                .iter()
                .filter(|o| o.layer_id == layer_id)
                .count()
            + self
                .dimensions
                .iter()
                .filter(|d| d.layer_id == layer_id)
                .count()
            + self
                .labels
                .iter()
                .filter(|l| l.layer_id == layer_id)
                .count()
    }

    // ---- Layer groups ----

    pub fn layer_group(&self, id: LayerGroupId) -> Option<&LayerGroup> {
        self.layer_groups.iter().find(|group| group.id == id)
    }

    pub fn layer_group_mut(&mut self, id: LayerGroupId) -> Option<&mut LayerGroup> {
        self.layer_groups.iter_mut().find(|group| group.id == id)
    }

    /// Layer group by name, ignoring case. Names are unique within a level.
    pub fn layer_group_by_name(&self, name: &str) -> Option<&LayerGroup> {
        self.layer_groups
            .iter()
            .find(|group| group.name.eq_ignore_ascii_case(name.trim()))
    }

    /// Groups in display order: those listed in `layer_group_order` first (in
    /// order), then the rest in table order.
    pub fn layer_groups_in_order(&self) -> Vec<&LayerGroup> {
        let mut ordered: Vec<&LayerGroup> = Vec::with_capacity(self.layer_groups.len());
        for id in &self.layer_group_order {
            if let Some(group) = self.layer_group(*id) {
                ordered.push(group);
            }
        }
        for group in &self.layer_groups {
            if !self.layer_group_order.contains(&group.id) {
                ordered.push(group);
            }
        }
        ordered
    }

    /// The layers that belong to a group.
    pub fn layers_in_group(&self, group_id: LayerGroupId) -> Vec<&Layer> {
        self.layer_group(group_id)
            .map(|group| {
                group
                    .layer_ids
                    .iter()
                    .filter_map(|id| self.layer(*id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Layers that belong to no group.
    pub fn ungrouped_layers(&self) -> Vec<&Layer> {
        self.layers
            .iter()
            .filter(|layer| {
                !self
                    .layer_groups
                    .iter()
                    .any(|g| g.layer_ids.contains(&layer.id))
            })
            .collect()
    }

    /// Add a layer group. Fails when the name is taken or blank.
    pub fn add_layer_group(
        &mut self,
        id: LayerGroupId,
        name: impl Into<String>,
    ) -> Result<(), CoreError> {
        let name = name.into();
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::invalid("layer group name cannot be empty"));
        }
        if self.layer_group_by_name(trimmed).is_some() {
            return Err(CoreError::invalid(format!(
                "a layer group named '{trimmed}' already exists"
            )));
        }
        self.layer_groups.push(LayerGroup::new(id, trimmed));
        self.layer_group_order.push(id);
        Ok(())
    }

    /// Remove a layer group. When `reassign_children` is true, child groups
    /// move to the deleted group's parent; layers fall out to ungrouped either
    /// way. Returns false when the group does not exist.
    pub fn remove_layer_group(&mut self, id: LayerGroupId, reassign_children: bool) -> bool {
        let Some(position) = self.layer_groups.iter().position(|g| g.id == id) else {
            return false;
        };
        let parent = self.layer_groups[position].parent_id;
        self.layer_groups.remove(position);
        self.layer_group_order.retain(|group_id| *group_id != id);
        if reassign_children {
            for group in &mut self.layer_groups {
                if group.parent_id == Some(id) {
                    group.parent_id = parent;
                }
            }
        } else {
            for group in &mut self.layer_groups {
                if group.parent_id == Some(id) {
                    group.parent_id = None;
                }
            }
        }
        true
    }

    /// Rename a layer group. Fails when the group is missing or the name is
    /// taken or blank.
    pub fn rename_layer_group(
        &mut self,
        id: LayerGroupId,
        name: impl Into<String>,
    ) -> Result<(), CoreError> {
        let name = name.into();
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::invalid("layer group name cannot be empty"));
        }
        if let Some(existing) = self.layer_group_by_name(trimmed) {
            if existing.id != id {
                return Err(CoreError::invalid(format!(
                    "a layer group named '{trimmed}' already exists"
                )));
            }
        }
        self.layer_group_mut(id)
            .ok_or_else(|| CoreError::invalid(format!("layer group {id} does not exist")))?
            .name = trimmed.to_owned();
        Ok(())
    }

    /// Put a layer in a group (`Some`) or take it out (`None`). The default
    /// layer may not be grouped. Returns false when the layer or group does
    /// not exist, or the layer is the default.
    pub fn assign_layer_to_group(
        &mut self,
        layer_id: LayerId,
        group_id: Option<LayerGroupId>,
    ) -> bool {
        if layer_id == LayerId::DEFAULT {
            return false;
        }
        if let Some(group_id) = group_id {
            if self.layer_group(group_id).is_none() {
                return false;
            }
        }
        let Some(layer) = self.layer_mut(layer_id) else {
            return false;
        };
        let _ = layer; // membership lives on the group, not the layer
        if let Some(group_id) = group_id {
            for group in &mut self.layer_groups {
                group.layer_ids.retain(|member| *member != layer_id);
            }
            if let Some(group) = self.layer_group_mut(group_id) {
                group.layer_ids.push(layer_id);
            }
        } else {
            for group in &mut self.layer_groups {
                group.layer_ids.retain(|member| *member != layer_id);
            }
        }
        true
    }

    /// Collapse or expand a group in the UI. Returns false when missing.
    pub fn set_layer_group_collapsed(&mut self, id: LayerGroupId, collapsed: bool) -> bool {
        match self.layer_group_mut(id) {
            Some(group) => {
                group.is_collapsed = collapsed;
                true
            }
            None => false,
        }
    }

    // ---- Layer states ----

    /// A saved layer state by name, ignoring case. Names are unique.
    pub fn layer_state(&self, name: &str) -> Option<&LayerState> {
        let trimmed = name.trim();
        self.layer_states
            .iter()
            .find(|state| state.name.eq_ignore_ascii_case(trimmed))
    }

    pub fn layer_state_mut(&mut self, name: &str) -> Option<&mut LayerState> {
        let trimmed = name.trim();
        self.layer_states
            .iter_mut()
            .find(|state| state.name.eq_ignore_ascii_case(trimmed))
    }

    /// Save the current layer configuration under a name. An existing state
    /// with the same name is replaced.
    pub fn save_layer_state(&mut self, name: impl Into<String>) -> Result<(), CoreError> {
        let name = name.into();
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::invalid("layer state name cannot be empty"));
        }
        let state = LayerState::new(trimmed, &self.layers);
        match self
            .layer_states
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(trimmed))
        {
            Some(position) => self.layer_states[position] = state,
            None => self.layer_states.push(state),
        }
        Ok(())
    }

    /// Restore a named layer state. Returns the number of layers changed, or
    /// an error when no state has that name.
    pub fn restore_layer_state(&mut self, name: &str) -> Result<usize, CoreError> {
        let state = self
            .layer_state(name)
            .ok_or_else(|| CoreError::invalid(format!("no layer state named '{name}'")))?;
        let snapshots = state.layer_snapshots.clone();
        let mut changed = 0;
        for snapshot in &snapshots {
            if let Some(layer) = self.layer_mut(snapshot.layer_id) {
                if LayerSnapshot::from_layer(layer) != *snapshot {
                    snapshot.apply_to_layer(layer);
                    changed += 1;
                }
            }
        }
        Ok(changed)
    }

    /// Delete a named layer state. Returns false when it does not exist.
    pub fn delete_layer_state(&mut self, name: &str) -> bool {
        let Some(position) = self
            .layer_states
            .iter()
            .position(|state| state.name.eq_ignore_ascii_case(name.trim()))
        else {
            return false;
        };
        self.layer_states.remove(position);
        true
    }

    pub fn construction_entity(&self, id: ConstructionId) -> Option<&ConstructionEntity> {
        self.construction.iter().find(|entity| entity.id == id)
    }

    pub fn construction_mut(&mut self, id: ConstructionId) -> Option<&mut ConstructionEntity> {
        self.construction.iter_mut().find(|entity| entity.id == id)
    }

    /// Guides that are currently painted.
    pub fn visible_construction(&self) -> impl Iterator<Item = &ConstructionEntity> {
        self.construction.iter().filter(|entity| entity.visible)
    }

    pub fn construction_count(&self) -> usize {
        self.construction.len()
    }

    pub fn openings_on(&self, wall: WallId) -> impl Iterator<Item = &Opening> {
        self.openings.iter().filter(move |o| o.host == wall)
    }

    pub fn wall_count(&self) -> usize {
        self.walls.len()
    }

    pub fn opening_count(&self) -> usize {
        self.openings.len()
    }

    pub fn dimension_count(&self) -> usize {
        self.dimensions.len()
    }

    /// The block definition with `id`, if this level holds it.
    pub fn block_def(&self, id: BlockId) -> Option<&BlockDef> {
        self.block_defs.iter().find(|d| d.id == id)
    }

    /// The block definition with `id`, mutably, if this level holds it.
    pub fn block_def_mut(&mut self, id: BlockId) -> Option<&mut BlockDef> {
        self.block_defs.iter_mut().find(|d| d.id == id)
    }

    /// Every instance that draws from `block_id`, in placement order.
    pub fn block_instances_of_def(&self, block_id: BlockId) -> Vec<&BlockInstance> {
        self.block_instances
            .iter()
            .filter(|instance| instance.block_id == block_id)
            .collect()
    }

    /// Every instance that draws from `block_id`, mutably, in placement
    /// order. Used to keep instance parameter values in step with the
    /// definition they draw from (T-228 P1).
    pub fn block_instances_of_def_mut(&mut self, block_id: BlockId) -> Vec<&mut BlockInstance> {
        self.block_instances
            .iter_mut()
            .filter(|instance| instance.block_id == block_id)
            .collect()
    }

    /// The block instance with `id`, if this level holds it.
    pub fn block_instance(&self, id: BlockId) -> Option<&BlockInstance> {
        self.block_instances
            .iter()
            .find(|instance| instance.id == id)
    }

    pub fn block_instance_mut(&mut self, id: BlockId) -> Option<&mut BlockInstance> {
        self.block_instances
            .iter_mut()
            .find(|instance| instance.id == id)
    }

    /// Move the block instance with `id` to `position`. Fails when the
    /// instance does not exist or the position is not finite.
    pub fn move_block_instance(&mut self, id: BlockId, position: Point2) -> Result<(), CoreError> {
        self.block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?
            .set_position(position)
    }

    /// Rotate the block instance with `id` to `rotation` radians about its
    /// origin. Fails when the instance does not exist or the rotation is not
    /// finite.
    pub fn rotate_block_instance(&mut self, id: BlockId, rotation: f64) -> Result<(), CoreError> {
        self.block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?
            .set_rotation(rotation)
    }

    /// Toggle the mirror flag of the block instance with `id`. Fails when the
    /// instance does not exist.
    pub fn flip_block_instance(&mut self, id: BlockId) -> Result<(), CoreError> {
        let instance = self
            .block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?;
        instance.toggle_flip();
        Ok(())
    }

    /// Set the grip at `grip_index` on the block instance with `id`. Fails when
    /// the instance does not exist or the grip index is out of range.
    pub fn grip_block_instance(&mut self, id: BlockId, grip_index: usize) -> Result<(), CoreError> {
        let instance = self
            .block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?;
        if grip_index >= instance.grips.len() {
            return Err(CoreError::invalid(format!(
                "grip index {} out of range (have {} grips)",
                grip_index,
                instance.grips.len()
            )));
        }
        let _ = instance.set_grip_active(grip_index);
        Ok(())
    }

    /// Move the active grip on the block instance with `id` by `delta` in
    /// level coordinates. Fails when the instance does not exist or no grip is
    /// currently active.
    pub fn move_block_instance_grip(
        &mut self,
        id: BlockId,
        grip_index: usize,
        delta: Point2,
    ) -> Result<(), CoreError> {
        let instance = self
            .block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?;
        if grip_index >= instance.grips.len() {
            return Err(CoreError::invalid(format!(
                "grip index {} out of range (have {} grips)",
                grip_index,
                instance.grips.len()
            )));
        }
        let _ = instance.move_grip(grip_index, delta);
        Ok(())
    }

    /// Release the active grip on the block instance with `id`. Fails when the
    /// instance does not exist or no grip is currently active.
    pub fn release_block_instance_grip(&mut self, id: BlockId) -> Result<(), CoreError> {
        let instance = self
            .block_instance_mut(id)
            .ok_or(CoreError::BlockInstanceNotFound(id))?;
        instance.release_grip();
        Ok(())
    }

    /// Which block instance (if any) lies under `point` in level coordinates.
    ///
    /// Each instance's definition is transformed by its position, rotation and
    /// flip, and the point is tested against the transformed geometry's
    /// bounding box. Instances placed later are drawn on top, so they are
    /// tested first. Returns `None` when the point is not finite, hits nothing,
    /// or every instance above it references a missing definition.
    pub fn hit_test_block_instance(&self, point: Point2) -> Option<BlockId> {
        if !point.is_finite() {
            return None;
        }
        for instance in self.block_instances.iter().rev() {
            let Some(def) = self.block_def(instance.block_id) else {
                continue;
            };
            let points: Vec<Point2> = def
                .local_points()
                .into_iter()
                .map(|local| instance.transform_point(local))
                .collect();
            if let Some(bounds) = Bounds::from_points(&points) {
                if bounds.contains(point) {
                    return Some(instance.id);
                }
            }
        }
        None
    }

    /// Bounds of every wall band on this level, for zoom-to-fit and the sheet
    /// layout. `None` when the level is empty.
    pub fn extent(&self) -> Option<Bounds> {
        let mut bounds: Option<Bounds> = None;
        for wall in &self.walls {
            if let Some(corners) = wall.footprint() {
                if let Some(wall_bounds) = Bounds::from_points(&corners) {
                    match &mut bounds {
                        Some(existing) => existing.include(wall_bounds),
                        None => bounds = Some(wall_bounds),
                    }
                }
            }
        }
        bounds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construction::ConstructionKind;
    use crate::dimension::{Dimension, DimensionKind};
    use crate::geom::Point2;

    #[test]
    fn empty_level_has_no_extent() {
        let level = Level::new(LevelId(1), "Level 0", 0.0);
        assert!(level.extent().is_none());
        assert_eq!(level.wall_count(), 0);
        assert_eq!(level.dimension_count(), 0);
    }

    #[test]
    fn extent_covers_the_wall_bands_not_just_centrelines() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.walls.push(Wall::new(
            WallId(1),
            Point2::new(0.0, 0.0),
            Point2::new(2000.0, 0.0),
            200.0,
            2800.0,
        ));
        let bounds = level.extent().expect("extent");
        assert_eq!(bounds.width(), 2000.0);
        assert_eq!(bounds.height(), 200.0);
        assert_eq!(bounds.min.y, -100.0);
        assert_eq!(bounds.max.y, 100.0);
    }

    #[test]
    fn openings_are_found_by_host() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.openings.push(Opening::new(
            OpeningId(1),
            crate::opening::OpeningKind::Door,
            WallId(1),
            2000.0,
        ));
        level.openings.push(Opening::new(
            OpeningId(2),
            crate::opening::OpeningKind::Window,
            WallId(2),
            2000.0,
        ));
        let on_first: Vec<_> = level.openings_on(WallId(1)).collect();
        assert_eq!(on_first.len(), 1);
        assert_eq!(on_first[0].id, OpeningId(1));
    }

    #[test]
    fn dimensions_are_found_by_id() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.dimensions.push(Dimension::new(
            DimensionId(7),
            DimensionKind::LinearHorizontal,
            Point2::new(0.0, 0.0),
            Point2::new(3000.0, 0.0),
            500.0,
        ));
        assert_eq!(level.dimension_count(), 1);
        let dimension = level.dimension(DimensionId(7)).expect("dimension");
        assert_eq!(dimension.kind, DimensionKind::LinearHorizontal);
        level
            .dimension_mut(DimensionId(7))
            .expect("dimension")
            .offset = 700.0;
        assert_eq!(
            level.dimension(DimensionId(7)).expect("dimension").offset,
            700.0
        );
        assert!(level.dimension(DimensionId(8)).is_none());
    }

    #[test]
    fn levels_saved_before_dimensions_still_load() {
        let json = r#"{
            "id": 1,
            "name": "Level 0",
            "elevation": 0.0,
            "walls": [],
            "openings": []
        }"#;
        let level: Level = serde_json::from_str(json).expect("old level");
        assert!(level.dimensions.is_empty());
        assert!(level.labels.is_empty());
        assert!(
            level.layers.is_empty(),
            "the loader migrates the default layer"
        );
        assert!(level.construction.is_empty());
        assert!(level.constraints.is_empty());
    }

    #[test]
    fn levels_saved_before_constraints_still_load() {
        let json = r#"{
            "id": 1,
            "name": "Level 0",
            "elevation": 0.0,
            "walls": [],
            "openings": []
        }"#;
        let level: Level = serde_json::from_str(json).expect("old level");
        assert!(
            level.constraints.is_empty(),
            "a level written before constraints existed loads with none"
        );
    }

    #[test]
    fn constraints_survive_a_save_and_load() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.constraints.push(Constraint::PerpendicularDistance {
            dimension: DimensionId(7),
            wall_id: WallId(2),
            param: 0.25,
        });
        level.constraints.push(Constraint::EqualLength {
            a: DimensionId(7),
            b: DimensionId(8),
        });
        let json = serde_json::to_string(&level).expect("serialize");
        let back: Level = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.constraints, level.constraints);
        assert_eq!(back, level);
    }

    #[test]
    fn labels_are_found_by_id() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.labels.push(PlanLabel::new(
            LabelId(7),
            Point2::new(1000.0, 500.0),
            "Living room",
        ));
        let label = level.label(LabelId(7)).expect("label");
        assert_eq!(label.text, "Living room");
        level.label_mut(LabelId(7)).expect("label").text = "Kitchen".into();
        assert_eq!(level.label(LabelId(7)).expect("label").text, "Kitchen");
        assert!(level.label(LabelId(8)).is_none());
    }

    #[test]
    fn labels_survive_a_save_and_load() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.labels.push(PlanLabel::new(
            LabelId(3),
            Point2::new(1200.0, 800.0),
            "Bedroom",
        ));
        let json = serde_json::to_string(&level).expect("serialize");
        let back: Level = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.labels, level.labels);
        assert_eq!(back, level);
    }

    #[test]
    fn a_new_level_has_the_default_layer() {
        let level = Level::new(LevelId(1), "Level 0", 0.0);
        assert_eq!(level.layers.len(), 1);
        let layer = level.layer(LayerId::DEFAULT).expect("default layer");
        assert_eq!(layer.name, "0");
        assert!(layer.is_default());
    }

    #[test]
    fn layers_are_found_by_id_and_name() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        assert!(level.layer(LayerId(2)).is_some());
        assert_eq!(level.layer_by_name("walls").map(|l| l.id), Some(LayerId(2)));
        assert!(level.layer_by_name("missing").is_none());
        level.layer_mut(LayerId(2)).expect("layer").visible = false;
        assert!(!level.layer(LayerId(2)).expect("layer").visible);
    }

    #[test]
    fn an_entity_can_move_layer_and_both_copies_follow() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let wall_id = WallId(2);
        level.walls.push(Wall::new(
            wall_id,
            Point2::new(0.0, 0.0),
            Point2::new(3000.0, 0.0),
            200.0,
            2800.0,
        ));
        let selector = EntitySelector::Wall(wall_id);
        assert_eq!(level.entity_layer(selector), Some(LayerId::DEFAULT));
        assert!(level.set_entity_layer(selector, LayerId(5)));
        assert_eq!(level.entity_layer(selector), Some(LayerId(5)));
        assert_eq!(
            level.entity_style(selector).map(|style| style.layer_id),
            Some(LayerId(5))
        );
        assert!(!level.set_entity_layer(EntitySelector::Wall(WallId(99)), LayerId(5)));
    }

    #[test]
    fn entity_counts_are_per_layer() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        level.walls.push(
            Wall::new(
                WallId(3),
                Point2::new(0.0, 0.0),
                Point2::new(3000.0, 0.0),
                200.0,
                2800.0,
            )
            .on_layer(LayerId(2)),
        );
        level.labels.push(
            PlanLabel::new(LabelId(4), Point2::new(100.0, 100.0), "Hall").on_layer(LayerId(2)),
        );
        assert_eq!(level.entity_count_on_layer(LayerId(2)), 2);
        assert_eq!(level.entity_count_on_layer(LayerId::DEFAULT), 0);
    }

    #[test]
    fn construction_guides_are_found_and_filtered_by_visibility() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.construction.push(ConstructionEntity::new(
            ConstructionId(2),
            ConstructionKind::Line {
                start: Point2::new(0.0, 0.0),
                end: Point2::new(1000.0, 0.0),
            },
        ));
        level.construction.push(ConstructionEntity::new(
            ConstructionId(3),
            ConstructionKind::Circle {
                center: Point2::new(500.0, 500.0),
                radius: 100.0,
            },
        ));
        level
            .construction_mut(ConstructionId(3))
            .expect("guide")
            .visible = false;

        assert_eq!(level.construction_count(), 2);
        assert!(level.construction_entity(ConstructionId(2)).is_some());
        assert_eq!(level.visible_construction().count(), 1);
        assert!(level.construction_entity(ConstructionId(9)).is_none());
    }

    #[test]
    fn layers_and_guides_survive_a_save_and_load() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        level.construction.push(ConstructionEntity::new(
            ConstructionId(3),
            ConstructionKind::Ray {
                origin: Point2::ORIGIN,
                direction: crate::geom::Vec2::new(1.0, 0.0),
            },
        ));
        let json = serde_json::to_string(&level).expect("serialize");
        let back: Level = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, level);
    }

    #[test]
    fn block_def_can_be_added_and_found() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let def = BlockDef::new(BlockId(1), "Header").add_entity(crate::block::BlockEntity::Wall(
            crate::wall::Wall::new(
                crate::ids::WallId(1),
                Point2::new(0.0, 0.0),
                Point2::new(900.0, 0.0),
                100.0,
                2100.0,
            ),
        ));
        level.block_defs.push(def);
        assert!(level.block_def(BlockId(1)).is_some());
        assert_eq!(level.block_def(BlockId(1)).expect("def").name, "Header");
        assert!(level.block_def(BlockId(99)).is_none());
    }

    #[test]
    fn block_instances_of_def_counts_placements() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.block_defs.push(BlockDef::new(BlockId(5), "Door"));
        level
            .block_instances
            .push(BlockInstance::new(BlockId(5), Point2::new(100.0, 200.0)));
        level
            .block_instances
            .push(BlockInstance::new(BlockId(5), Point2::new(300.0, 400.0)));
        level
            .block_instances
            .push(BlockInstance::new(BlockId(99), Point2::new(0.0, 0.0)));
        assert_eq!(level.block_instances_of_def(BlockId(5)).len(), 2);
        assert_eq!(level.block_instances_of_def(BlockId(99)).len(), 1);
        assert_eq!(level.block_instances_of_def(BlockId(7)).len(), 0);
    }

    #[test]
    fn block_instances_are_found_by_id() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let mut first = BlockInstance::new(BlockId(5), Point2::new(100.0, 200.0));
        first.id = BlockId(1);
        let mut second = BlockInstance::new(BlockId(5), Point2::new(300.0, 400.0));
        second.id = BlockId(2);
        level.block_instances.push(first);
        level.block_instances.push(second);

        assert_eq!(
            level.block_instance(BlockId(2)).map(|i| i.param),
            Some(Point2::new(300.0, 400.0))
        );
        level
            .block_instance_mut(BlockId(1))
            .expect("instance")
            .rotation = 0.5;
        assert_eq!(
            level.block_instance(BlockId(1)).expect("instance").rotation,
            0.5
        );
        assert!(level.block_instance(BlockId(9)).is_none());
        assert!(level.block_instance_mut(BlockId(9)).is_none());
    }

    #[test]
    fn block_instances_can_be_moved_rotated_and_flipped() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let mut instance = BlockInstance::new(BlockId(5), Point2::new(100.0, 200.0));
        instance.id = BlockId(3);
        level.block_instances.push(instance);

        level
            .move_block_instance(BlockId(3), Point2::new(900.0, 800.0))
            .expect("move");
        level
            .rotate_block_instance(BlockId(3), -0.25)
            .expect("rotate");
        level.flip_block_instance(BlockId(3)).expect("flip");
        level.flip_block_instance(BlockId(3)).expect("flip back");
        let edited = level.block_instance(BlockId(3)).expect("instance");
        assert_eq!(edited.param, Point2::new(900.0, 800.0));
        assert_eq!(edited.rotation, -0.25);
        assert!(!edited.flipped);
    }

    #[test]
    fn block_instance_edits_refuse_missing_instances_and_bad_numbers() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let mut instance = BlockInstance::new(BlockId(5), Point2::new(100.0, 200.0));
        instance.id = BlockId(3);
        level.block_instances.push(instance);
        level
            .move_block_instance(BlockId(3), Point2::new(900.0, 800.0))
            .expect("move");
        level
            .rotate_block_instance(BlockId(3), -0.25)
            .expect("rotate");

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = level
                .move_block_instance(BlockId(3), Point2::new(bad, 0.0))
                .expect_err("not a position");
            assert!(error.to_string().contains("finite position"));
            let error = level
                .rotate_block_instance(BlockId(3), bad)
                .expect_err("not an angle");
            assert!(error.to_string().contains("finite rotation"));
        }

        let missing = BlockId(404);
        assert!(matches!(
            level.move_block_instance(missing, Point2::new(0.0, 0.0)),
            Err(CoreError::BlockInstanceNotFound(gone)) if gone == missing
        ));
        assert!(matches!(
            level.rotate_block_instance(missing, 0.0),
            Err(CoreError::BlockInstanceNotFound(_))
        ));
        assert!(matches!(
            level.flip_block_instance(missing),
            Err(CoreError::BlockInstanceNotFound(_))
        ));

        let edited = level.block_instance(BlockId(3)).expect("instance");
        assert_eq!(
            edited.param,
            Point2::new(900.0, 800.0),
            "a rejected edit leaves the instance alone"
        );
        assert_eq!(edited.rotation, -0.25);
        assert!(!edited.flipped);
    }

    #[test]
    fn block_fields_load_empty_when_missing_from_file() {
        let json = r#"{
            "id": 1,
            "name": "Level 0",
            "elevation": 0.0,
            "walls": [],
            "openings": []
        }"#;
        let level: Level = serde_json::from_str(json).expect("old level");
        assert!(level.block_defs.is_empty());
        assert!(level.block_instances.is_empty());
    }

    #[test]
    fn block_defs_and_instances_survive_a_save_and_load() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        let def = BlockDef::new(BlockId(1), "Header").add_entity(crate::block::BlockEntity::Wall(
            crate::wall::Wall::new(
                crate::ids::WallId(1),
                Point2::new(0.0, 0.0),
                Point2::new(900.0, 0.0),
                100.0,
                2100.0,
            ),
        ));
        level.block_defs.push(def);
        level
            .block_instances
            .push(BlockInstance::new(BlockId(1), Point2::new(100.0, 200.0)));
        let json = serde_json::to_string(&level).expect("serialize");
        let back: Level = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, level);
        assert_eq!(back.block_defs.len(), 1);
        assert_eq!(back.block_instances.len(), 1);
    }

    fn wall_def(def_id: BlockId, wall_id: crate::ids::WallId, length: f64) -> BlockDef {
        BlockDef::new(def_id, "Header").add_entity(crate::block::BlockEntity::Wall(
            crate::wall::Wall::new(
                wall_id,
                Point2::new(0.0, 0.0),
                Point2::new(length, 0.0),
                100.0,
                2100.0,
            ),
        ))
    }

    #[test]
    fn a_click_inside_an_instances_bounds_finds_it() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .block_defs
            .push(wall_def(BlockId(1), crate::ids::WallId(1), 900.0));
        let mut instance = BlockInstance::new(BlockId(1), Point2::new(100.0, 200.0));
        instance.id = BlockId(77);
        level.block_instances.push(instance);

        // The wall band (x 0..900, y ±50) lands at x 100..1000, y 150..250.
        assert_eq!(
            level.hit_test_block_instance(Point2::new(500.0, 200.0)),
            Some(BlockId(77))
        );
        assert_eq!(
            level.hit_test_block_instance(Point2::new(5000.0, 5000.0)),
            None
        );
    }

    #[test]
    fn hit_test_respects_rotation_and_flip() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        // A vertical measuring line spans local y 0..1000 at x = 0, which the
        // flip mirrors below the block origin and a quarter turn swings onto
        // the negative x-axis.
        let def = BlockDef::new(BlockId(1), "Marker").add_entity(
            crate::block::BlockEntity::Dimension(crate::dimension::Dimension::new(
                crate::ids::DimensionId(1),
                DimensionKind::LinearVertical,
                Point2::new(0.0, 0.0),
                Point2::new(0.0, 1000.0),
                0.0,
            )),
        );
        level.block_defs.push(def);

        let mut plain = BlockInstance::new(BlockId(1), Point2::new(0.0, 0.0));
        plain.id = BlockId(81);
        level.block_instances.push(plain);
        assert_eq!(
            level.hit_test_block_instance(Point2::new(0.0, 500.0)),
            Some(BlockId(81))
        );

        let mut rotated = BlockInstance::new(BlockId(1), Point2::new(0.0, 0.0));
        rotated.id = BlockId(82);
        rotated.rotation = std::f64::consts::FRAC_PI_2;
        level.block_instances[0] = rotated;
        assert_eq!(
            level.hit_test_block_instance(Point2::new(-500.0, 0.0)),
            Some(BlockId(82))
        );
        assert_eq!(level.hit_test_block_instance(Point2::new(500.0, 0.0)), None);

        let mut flipped = BlockInstance::new(BlockId(1), Point2::new(0.0, 0.0));
        flipped.id = BlockId(83);
        flipped.toggle_flip();
        level.block_instances[0] = flipped;
        assert_eq!(
            level.hit_test_block_instance(Point2::new(0.0, -500.0)),
            Some(BlockId(83))
        );
        assert_eq!(level.hit_test_block_instance(Point2::new(0.0, 500.0)), None);
    }

    #[test]
    fn hit_test_rejects_non_finite_points() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .block_defs
            .push(wall_def(BlockId(1), crate::ids::WallId(1), 900.0));
        level
            .block_instances
            .push(BlockInstance::new(BlockId(1), Point2::new(0.0, 0.0)));
        assert_eq!(
            level.hit_test_block_instance(Point2::new(f64::NAN, 0.0)),
            None
        );
        assert_eq!(
            level.hit_test_block_instance(Point2::new(0.0, f64::INFINITY)),
            None
        );
    }

    #[test]
    fn hit_test_prefers_the_topmost_instance() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .block_defs
            .push(wall_def(BlockId(1), crate::ids::WallId(1), 900.0));
        let mut lower = BlockInstance::new(BlockId(1), Point2::new(100.0, 200.0));
        lower.id = BlockId(101);
        let mut upper = BlockInstance::new(BlockId(1), Point2::new(100.0, 200.0));
        upper.id = BlockId(102);
        level.block_instances.push(lower);
        level.block_instances.push(upper);
        // Both bounds cover the point; the later-placed instance is on top.
        assert_eq!(
            level.hit_test_block_instance(Point2::new(500.0, 200.0)),
            Some(BlockId(102))
        );
    }

    #[test]
    fn hit_test_skips_instances_with_missing_definitions() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .block_defs
            .push(wall_def(BlockId(1), crate::ids::WallId(1), 900.0));
        let mut valid = BlockInstance::new(BlockId(1), Point2::new(100.0, 200.0));
        valid.id = BlockId(91);
        let mut orphan = BlockInstance::new(BlockId(99), Point2::new(100.0, 200.0));
        orphan.id = BlockId(92);
        level.block_instances.push(valid);
        level.block_instances.push(orphan);
        // The orphan sits on top but has no definition, so the valid
        // instance underneath answers the query.
        assert_eq!(
            level.hit_test_block_instance(Point2::new(500.0, 200.0)),
            Some(BlockId(91))
        );
        // With nothing under the point at all, the answer is None.
        assert_eq!(
            level.hit_test_block_instance(Point2::new(5000.0, 0.0)),
            None
        );
    }

    #[test]
    fn layer_groups_are_created_found_and_renamed() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .add_layer_group(LayerGroupId(1), "Architectural")
            .expect("create group");
        assert!(level.layer_group(LayerGroupId(1)).is_some());
        assert!(level.layer_group_by_name("ARCHITECTURAL").is_some());

        // Duplicate names are rejected, blank names are rejected.
        assert!(level
            .add_layer_group(LayerGroupId(2), "architectural")
            .is_err());
        assert!(level.add_layer_group(LayerGroupId(2), "   ").is_err());

        level
            .rename_layer_group(LayerGroupId(1), "Architecture")
            .expect("rename");
        assert_eq!(
            level.layer_group(LayerGroupId(1)).expect("group").name,
            "Architecture"
        );
        assert!(level
            .rename_layer_group(LayerGroupId(9), "Missing")
            .is_err());
        assert!(level.rename_layer_group(LayerGroupId(1), "   ").is_err());
    }

    #[test]
    fn layers_join_and_leave_groups() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        level.layers.push(Layer::new(LayerId(3), "Doors"));
        level
            .add_layer_group(LayerGroupId(1), "Architectural")
            .expect("group");

        assert!(level.assign_layer_to_group(LayerId(2), Some(LayerGroupId(1))));
        assert_eq!(level.layers_in_group(LayerGroupId(1)).len(), 1);
        assert_eq!(level.ungrouped_layers().len(), 2); // default layer + Doors

        // Moving the same layer again must not duplicate it in the group.
        assert!(level.assign_layer_to_group(LayerId(2), Some(LayerGroupId(1))));
        assert_eq!(level.layers_in_group(LayerGroupId(1)).len(), 1);

        // Ungrouping returns it to the ungrouped pool.
        assert!(level.assign_layer_to_group(LayerId(2), None));
        assert!(level.layers_in_group(LayerGroupId(1)).is_empty());

        // The default layer can never be grouped.
        assert!(!level.assign_layer_to_group(LayerId::DEFAULT, Some(LayerGroupId(1))));

        // Unknown layers and groups are refused.
        assert!(!level.assign_layer_to_group(LayerId(99), Some(LayerGroupId(1))));
        assert!(!level.assign_layer_to_group(LayerId(2), Some(LayerGroupId(99))));
    }

    #[test]
    fn removing_a_group_reassigns_children_and_keeps_layers() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        level
            .add_layer_group(LayerGroupId(1), "Parent")
            .expect("parent");
        level
            .add_layer_group(LayerGroupId(2), "Child")
            .expect("child");
        level
            .layer_group_mut(LayerGroupId(2))
            .expect("child")
            .parent_id = Some(LayerGroupId(1));
        assert!(level.assign_layer_to_group(LayerId(2), Some(LayerGroupId(2))));

        assert!(level.remove_layer_group(LayerGroupId(1), true));
        assert_eq!(
            level.layer_group(LayerGroupId(2)).expect("child").parent_id,
            None
        );
        assert!(level.layer(LayerId(2)).is_some()); // layers are untouched
        assert!(!level.remove_layer_group(LayerGroupId(1), true));
    }

    #[test]
    fn group_order_controls_display() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level
            .add_layer_group(LayerGroupId(1), "First")
            .expect("first");
        level
            .add_layer_group(LayerGroupId(2), "Second")
            .expect("second");
        // Table order is 1, 2; flip the display order.
        level.layer_group_order = vec![LayerGroupId(2), LayerGroupId(1)];
        let names: Vec<&str> = level
            .layer_groups_in_order()
            .iter()
            .map(|g| g.name.as_str())
            .collect();
        assert_eq!(names, vec!["Second", "First"]);
    }

    #[test]
    fn layer_states_save_restore_and_delete() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));

        level.save_layer_state("All Visible").expect("save");
        assert_eq!(level.layer_states.len(), 1);
        assert!(level.layer_state("all visible").is_some());

        // Hide the wall layer, then restore the state.
        level.layer_mut(LayerId(2)).expect("layer").visible = false;
        let changed = level.restore_layer_state("All Visible").expect("restore");
        assert_eq!(changed, 1);
        assert!(level.layer(LayerId(2)).expect("layer").visible);

        // Restoring an unchanged state changes nothing.
        assert_eq!(
            level.restore_layer_state("All Visible").expect("restore"),
            0
        );

        // Saving again with the same name replaces the state.
        level.layer_mut(LayerId(2)).expect("layer").visible = false;
        level.save_layer_state("all visible").expect("replace");
        assert_eq!(level.layer_states.len(), 1);
        // The replaced state records the wall layer as hidden, so after making
        // it visible again a restore must hide it once more.
        level.layer_mut(LayerId(2)).expect("layer").visible = true;
        assert!(level.restore_layer_state("All Visible").expect("restore") >= 1);
        assert!(!level.layer(LayerId(2)).expect("layer").visible);

        // Deleting is case-insensitive; a second delete fails.
        assert!(level.delete_layer_state("ALL VISIBLE"));
        assert!(!level.delete_layer_state("ALL VISIBLE"));

        // Blank names and unknown states are errors.
        assert!(level.save_layer_state("   ").is_err());
        assert!(level.restore_layer_state("missing").is_err());
    }

    #[test]
    fn groups_and_states_survive_a_save_and_load() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Walls"));
        level
            .add_layer_group(LayerGroupId(1), "Architectural")
            .expect("group");
        assert!(level.assign_layer_to_group(LayerId(2), Some(LayerGroupId(1))));
        level.set_layer_group_collapsed(LayerGroupId(1), true);
        level.save_layer_state("Saved").expect("state");

        let json = serde_json::to_string(&level).expect("serialize");
        let back: Level = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, level);
    }

    #[test]
    fn a_level_saved_before_groups_and_states_still_loads() {
        let json = r#"{
            "id": 1,
            "name": "Level 0",
            "elevation": 0.0,
            "layers": [{ "id": 0, "name": "0" }],
            "walls": [],
            "openings": []
        }"#;
        let level: Level = serde_json::from_str(json).expect("old level");
        assert!(level.layer_groups.is_empty());
        assert!(level.layer_states.is_empty());
        assert!(level.layer_group_order.is_empty());
        assert_eq!(level.layers.len(), 1);
    }

    // T-227i integration tests for layer groups and states

    /// Test: full workflow from create → groups → assign → states → restore → verify all properties
    #[test]
    fn layer_groups_full_workflow() {
        use crate::Layer;

        let mut level = Level::new(LevelId(1), "Level 0", 0.0);

        // Create layers
        level.layers.push(Layer::new(LayerId(5), "Wall Layer"));
        level.layers.push(Layer::new(LayerId(6), "Door Layer"));
        level.layers.push(Layer::new(LayerId(7), "Window Layer"));

        // Create groups
        level
            .add_layer_group(LayerGroupId(1), "Architectural")
            .expect("create Architectural group");
        level
            .add_layer_group(LayerGroupId(2), "Doors")
            .expect("create Doors group");

        // Assign layers to groups
        assert!(level.assign_layer_to_group(LayerId(7), Some(LayerGroupId(2))));
        assert!(level.assign_layer_to_group(LayerId(6), Some(LayerGroupId(2))));
        assert!(level.assign_layer_to_group(LayerId(5), Some(LayerGroupId(1))));

        // Verify assignments
        let arch_layers: Vec<LayerId> = level
            .layers_in_group(LayerGroupId(1))
            .into_iter()
            .map(|l| l.id)
            .collect();
        assert!(arch_layers.contains(&LayerId(5)));

        // Set some layer properties
        level.layer_mut(LayerId(6)).expect("door layer").visible = false;
        level.set_layer_group_collapsed(LayerGroupId(2), true);

        // Save full state (door layer hidden).
        level.save_layer_state("Doors Hidden").expect("save state");

        // Change a layer after saving, so restoring has something to undo.
        level.layer_mut(LayerId(6)).expect("door layer").visible = true;

        // Restore and verify the saved state comes back.
        let changes = level
            .restore_layer_state("Doors Hidden")
            .expect("restore state");
        assert!(changes >= 1);
        assert!(!level.layer(LayerId(6)).expect("door layer").visible);
        assert!(level.layer_state("doors hidden").is_some());
    }

    /// Test: delete group with reassignment → layers move to parent/ungrouped
    #[test]
    fn delete_group_reassigns_to_parent_or_ungrouped() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(9), "Wall"));
        level.layers.push(Layer::new(LayerId(10), "Door"));

        // Create nested groups: Parent -> Child
        level
            .add_layer_group(LayerGroupId(1), "Parent")
            .expect("parent");
        level
            .add_layer_group(LayerGroupId(2), "Child")
            .expect("child");
        level
            .layer_group_mut(LayerGroupId(2))
            .expect("child")
            .parent_id = Some(LayerGroupId(1));
        level
            .layer_group_mut(LayerGroupId(1))
            .expect("parent")
            .layer_ids
            .push(LayerId(10)); // Door in Child group

        // Delete Parent with reassign → Child's layers go to ungrouped
        assert!(level.remove_layer_group(LayerGroupId(1), true));
        assert_eq!(level.layer_groups.len(), 1); // Only Child remains
        assert!(level.layer(LayerId(9)).is_some());
        assert!(level.layer(LayerId(10)).is_some());
    }

    /// Test: nested groups (parent → child → layers)
    #[test]
    fn nested_layer_groups_work() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(8), "Beam"));

        level
            .add_layer_group(LayerGroupId(1), "Structural")
            .expect("structural");
        level
            .add_layer_group(LayerGroupId(2), "Steel")
            .expect("steel");
        level
            .layer_group_mut(LayerGroupId(2))
            .expect("steel")
            .parent_id = Some(LayerGroupId(1));

        assert!(level.assign_layer_to_group(LayerId(8), Some(LayerGroupId(2))));

        let in_steel = level.layers_in_group(LayerGroupId(2));
        assert_eq!(in_steel.len(), 1);
        assert_eq!(in_steel[0].id, LayerId(8));
    }

    /// Test: a saved layer state survives a session boundary — the level is
    /// written to disk and read back into a *new* instance, which is what a
    /// restarted app holds. The state is still there and still restores.
    ///
    /// The settings-file round trip belongs to the app crate (`AppSettings`
    /// lives there, not in the core); this is the core-level half of the
    /// same promise.
    #[test]
    fn a_saved_layer_state_survives_a_session_boundary() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(2), "Test Layer"));
        level.layer_mut(LayerId(2)).expect("layer").visible = false;
        level.save_layer_state("Test State").expect("save");

        // Write the level out and read it back into a fresh instance: the
        // next session's copy of this level.
        let json = serde_json::to_string(&level).expect("serialize level");
        let mut next_session: Level = serde_json::from_str(&json).expect("deserialize level");

        assert_eq!(next_session.layer_states.len(), 1);
        assert!(next_session.layer_state("test state").is_some());

        // The state still restores onto the layers it describes: change the
        // layer after the round trip, then restore the saved (hidden) state.
        next_session.layer_mut(LayerId(2)).expect("layer").visible = true;
        let changes = next_session
            .restore_layer_state("Test State")
            .expect("restore state");
        assert_eq!(changes, 1);
        assert!(!next_session.layer(LayerId(2)).expect("layer").visible);
    }

    /// Test: validation errors (duplicate names, default layer grouping, etc.)
    #[test]
    fn layer_group_validation_errors() {
        let mut level = Level::new(LevelId(1), "Level 0", 0.0);
        level.layers.push(Layer::new(LayerId(3), "Test Layer"));

        // Duplicate names rejected
        level
            .add_layer_group(LayerGroupId(1), "Group One")
            .expect("first group");
        assert!(level.add_layer_group(LayerGroupId(2), "GROUP ONE").is_err());

        // Blank names rejected
        assert!(level.add_layer_group(LayerGroupId(2), "").is_err());
        assert!(level.add_layer_group(LayerGroupId(2), "   ").is_err());

        // Default layer cannot be grouped
        assert!(!level.assign_layer_to_group(LayerId::DEFAULT, Some(LayerGroupId(1))));

        // Unknown group rejects assign
        assert!(!level.assign_layer_to_group(LayerId(11), Some(LayerGroupId(99))));
    }
}
