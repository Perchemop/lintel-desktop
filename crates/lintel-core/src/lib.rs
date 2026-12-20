//! Lintel core: the drafting domain, with no window, GPU or display in sight.
//!
//! Layering (addendum K.3): this crate owns the model, the commands that change
//! it, the geometry derived from it, the project file and the drawing-set
//! export. The desktop shell in `apps/lintel` paints this state and turns
//! input into [`Command`]s; it is the only place that knows about pixels.
//!
//! Every workflow test runs headless against this crate, so the behaviour a
//! user gets is the behaviour CI proves.

pub mod block;
pub mod command;
pub mod constraint;
pub mod construction;
pub mod dimension;
pub mod document;
pub mod error;
pub mod geom;
pub mod ids;
pub mod join;
pub mod label;
pub mod layer;
pub mod level;
pub mod measurements;
pub mod opening;
pub mod pdf;
pub mod persistence;
pub mod project;
pub mod room;
pub mod schedule;
pub mod selection;
pub mod snap;
pub mod title_block;
pub mod units;
pub mod viewport;
pub mod wall;

pub use block::{
    BlockDef, BlockEntity, BlockId, BlockInstance, BlockParameter, GripDef, ParameterKind,
};
pub use command::{Applied, Command};
pub use constraint::{
    apply_constraints_to_anchors, solve_constraints, Constraint, ResolvedConstraint,
};
pub use construction::{ConstructionEntity, ConstructionKind};
pub use dimension::{Dimension, DimensionAnchor, DimensionKind};
pub use document::Document;
pub use error::CoreError;
pub use geom::{Bounds, Point2};
pub use ids::{
    ConstructionId, DimensionId, EntityId, LabelId, LayerGroupId, LayerId, LevelId, OpeningId,
    WallId,
};
pub use join::{Hit, PlanGeometry};
pub use label::PlanLabel;
pub use layer::{
    EntitySelector, EntityStyle, Layer, LayerGroup, LayerProperty, LayerPropertyChange,
    LayerSnapshot, LayerState, Linetype, Rgb,
};
pub use measurements::{LevelTotals, Measurements, ProjectTotals};
pub use project::Project;
pub use room::Room;
pub use schedule::ScheduleRow;
pub use selection::{select, EntityType, Selection, SelectionFilter, SelectionMode};
pub use title_block::TitleBlock;
pub use units::{format_area, UnitSystem};
pub use viewport::Viewport;
