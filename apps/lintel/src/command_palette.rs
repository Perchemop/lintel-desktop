//! Command palette: the Ctrl+K launcher over every Lintel command.
//!
//! Pure UI over the same `lintel_core::command::Command` values the menus, the
//! inspector and the canvas apply: nothing here mutates the model, it asks
//! `LintelApp` to run an action. Actions that need a value (a new layer, a
//! renamed project) open a small form inside the same modal instead of
//! guessing one.

use eframe::egui;
use lintel_core::{
    block::BlockId,
    command::Command,
    document::Document,
    ids::{EntityId, LayerGroupId, LayerId},
    layer::{EntitySelector, LayerProperty, Linetype, Rgb},
};

use crate::LintelApp;
use crate::Tool;
use crate::canvas::{Draft, Selection, SnapModeKind};
use crate::theme::SPEC;

/// How many recent commands the palette remembers.
const MAX_RECENT: usize = 8;

/// How many rows fit before the list scrolls.
const ROW_HEIGHT: f32 = 26.0;

/// The number of rows the list shows before it scrolls.
const MAX_VISIBLE_ROWS: usize = 12;

/// The width of the palette modal.
const PALLETTE_WIDTH: f32 = 520.0;

/// The palette's own filter, picker and history state.
#[derive(Debug, Default)]
pub struct CommandPalette {
    /// Whether the modal is showing.
    open: bool,
    /// What the user has typed.
    query: String,
    /// Which filtered row is highlighted.
    selected: usize,
    /// Most recently used actions, newest last, capped at [`MAX_RECENT`].
    recent: Vec<PaletteAction>,
    /// A parameter form, shown in place of the results while it is open.
    pending: Option<PendingForm>,
}

impl CommandPalette {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Show the palette, ready to type into.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.pending = None;
    }

    /// Hide the palette and forget what was typed.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.selected = 0;
        self.pending = None;
    }

    /// Open the palette directly on a pre-built parameter form, skipping the
    /// searchable list. Keyboard shortcuts (T-227h) use this so a single key
    /// press lands straight on the form it means to fill in.
    pub fn open_form(&mut self, form: PendingForm) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.pending = Some(form);
    }

    /// Remember an action as recently used, newest last and never duplicated.
    fn remember(&mut self, action: PaletteAction) {
        self.recent.retain(|recent| *recent != action);
        self.recent.push(action);
        while self.recent.len() > MAX_RECENT {
            self.recent.remove(0);
        }
    }

    /// The recent list, newest first.
    fn recent_newest_first(&self) -> Vec<PaletteAction> {
        self.recent.iter().rev().copied().collect()
    }
}

/// One command in the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteAction {
    // Tools.
    SelectTool,
    WallTool,
    DoorTool,
    WindowTool,
    DimensionTool,
    LabelTool,
    MeasurementsTool,
    // File.
    NewPlan,
    OpenPlan,
    SavePlan,
    SavePlanAs,
    ExportSheet,
    ExportDrawingSet,
    // Edit.
    Undo,
    Redo,
    DeleteSelection,
    DuplicateSelection,
    SelectAll,
    ClearSelection,
    // View.
    ZoomFit,
    ToggleUnits,
    // Snapping.
    ToggleEndpoint,
    ToggleMidpoint,
    ToggleIntersection,
    TogglePerpendicular,
    ToggleTangent,
    ToggleGrid,
    ToggleOrtho,
    // Layers.
    CreateLayer,
    LayerVisible,
    LayerLocked,
    LayerPrintable,
    AssignSelectionToLayer,
    DeleteLayer,
    // Layer Groups.
    CreateLayerGroup,
    RenameLayerGroup,
    DeleteLayerGroup,
    AssignSelectionToLayerGroup,
    // Layer States.
    SaveLayerState,
    RestoreLayerState,
    DeleteLayerState,
    // Construction.
    ConstructionLineTool,
    ConstructionRayTool,
    ConstructionCircleTool,
    ConstructionArcTool,
    ConstructionVisible,
    DeleteConstruction,
    // Constraints.
    AddPerpendicularConstraint,
    RemoveConstraint,
    // Blocks.
    SelectBlockInstance,
    // Project.
    RenameProject,
    AddStorey,
    DeleteStorey,
    // Help.
    ShowAbout,
    ShowReleaseNotes,
    CheckForUpdates,
}

impl PaletteAction {
    /// Every action, in category order.
    pub const ALL: [PaletteAction; 56] = [
        PaletteAction::SelectTool,
        PaletteAction::WallTool,
        PaletteAction::DoorTool,
        PaletteAction::WindowTool,
        PaletteAction::DimensionTool,
        PaletteAction::LabelTool,
        PaletteAction::MeasurementsTool,
        PaletteAction::NewPlan,
        PaletteAction::OpenPlan,
        PaletteAction::SavePlan,
        PaletteAction::SavePlanAs,
        PaletteAction::ExportSheet,
        PaletteAction::ExportDrawingSet,
        PaletteAction::Undo,
        PaletteAction::Redo,
        PaletteAction::DeleteSelection,
        PaletteAction::DuplicateSelection,
        PaletteAction::SelectAll,
        PaletteAction::ClearSelection,
        PaletteAction::ZoomFit,
        PaletteAction::ToggleUnits,
        PaletteAction::ToggleEndpoint,
        PaletteAction::ToggleMidpoint,
        PaletteAction::ToggleIntersection,
        PaletteAction::TogglePerpendicular,
        PaletteAction::ToggleTangent,
        PaletteAction::ToggleGrid,
        PaletteAction::ToggleOrtho,
        PaletteAction::CreateLayer,
        PaletteAction::LayerVisible,
        PaletteAction::LayerLocked,
        PaletteAction::LayerPrintable,
        PaletteAction::AssignSelectionToLayer,
        PaletteAction::DeleteLayer,
        PaletteAction::CreateLayerGroup,
        PaletteAction::RenameLayerGroup,
        PaletteAction::DeleteLayerGroup,
        PaletteAction::AssignSelectionToLayerGroup,
        PaletteAction::SaveLayerState,
        PaletteAction::RestoreLayerState,
        PaletteAction::DeleteLayerState,
        PaletteAction::ConstructionLineTool,
        PaletteAction::ConstructionRayTool,
        PaletteAction::ConstructionCircleTool,
        PaletteAction::ConstructionArcTool,
        PaletteAction::ConstructionVisible,
        PaletteAction::DeleteConstruction,
        PaletteAction::AddPerpendicularConstraint,
        PaletteAction::RemoveConstraint,
        PaletteAction::SelectBlockInstance,
        PaletteAction::RenameProject,
        PaletteAction::AddStorey,
        PaletteAction::DeleteStorey,
        PaletteAction::ShowAbout,
        PaletteAction::ShowReleaseNotes,
        PaletteAction::CheckForUpdates,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PaletteAction::SelectTool => "Select tool",
            PaletteAction::WallTool => "Wall tool",
            PaletteAction::DoorTool => "Door tool",
            PaletteAction::WindowTool => "Window tool",
            PaletteAction::DimensionTool => "Dimension tool",
            PaletteAction::LabelTool => "Label tool",
            PaletteAction::MeasurementsTool => "Measurements tool",
            PaletteAction::NewPlan => "New plan",
            PaletteAction::OpenPlan => "Open plan",
            PaletteAction::SavePlan => "Save plan",
            PaletteAction::SavePlanAs => "Save plan as",
            PaletteAction::ExportSheet => "Export sheet",
            PaletteAction::ExportDrawingSet => "Export drawing set",
            PaletteAction::Undo => "Undo",
            PaletteAction::Redo => "Redo",
            PaletteAction::DeleteSelection => "Delete selection",
            PaletteAction::DuplicateSelection => "Duplicate selection",
            PaletteAction::SelectAll => "Select all",
            PaletteAction::ClearSelection => "Deselect all",
            PaletteAction::ZoomFit => "Zoom to fit",
            PaletteAction::ToggleUnits => "Switch Metric / Imperial",
            PaletteAction::ToggleEndpoint => "Snap: endpoint",
            PaletteAction::ToggleMidpoint => "Snap: midpoint",
            PaletteAction::ToggleIntersection => "Snap: intersection",
            PaletteAction::TogglePerpendicular => "Snap: perpendicular",
            PaletteAction::ToggleTangent => "Snap: tangent",
            PaletteAction::ToggleGrid => "Toggle grid",
            PaletteAction::ToggleOrtho => "Toggle orthogonal drawing",
            PaletteAction::CreateLayer => "Create layer",
            PaletteAction::LayerVisible => "Layer visibility",
            PaletteAction::LayerLocked => "Layer lock",
            PaletteAction::LayerPrintable => "Layer printable",
            PaletteAction::AssignSelectionToLayer => "Assign selection to layer",
            PaletteAction::DeleteLayer => "Delete layer",
            PaletteAction::CreateLayerGroup => "Create layer group",
            PaletteAction::RenameLayerGroup => "Rename layer group",
            PaletteAction::DeleteLayerGroup => "Delete layer group",
            PaletteAction::AssignSelectionToLayerGroup => "Assign selection to layer group",
            PaletteAction::SaveLayerState => "Save layer state",
            PaletteAction::RestoreLayerState => "Restore layer state",
            PaletteAction::DeleteLayerState => "Delete layer state",
            PaletteAction::ConstructionLineTool => "Construction line tool",
            PaletteAction::ConstructionRayTool => "Construction ray tool",
            PaletteAction::ConstructionCircleTool => "Construction circle tool",
            PaletteAction::ConstructionArcTool => "Construction arc tool",
            PaletteAction::ConstructionVisible => "Construction visibility",
            PaletteAction::DeleteConstruction => "Delete construction",
            PaletteAction::AddPerpendicularConstraint => "Add Perpendicular Distance Constraint",
            PaletteAction::RemoveConstraint => "Remove Constraint",
            PaletteAction::SelectBlockInstance => "Select block instance",
            PaletteAction::RenameProject => "Rename project",
            PaletteAction::AddStorey => "Add storey",
            PaletteAction::DeleteStorey => "Delete storey",
            PaletteAction::ShowAbout => "About Lintel",
            PaletteAction::ShowReleaseNotes => "Release notes",
            PaletteAction::CheckForUpdates => "Check for updates",
        }
    }

    /// The keyboard shortcut, shown on the right of the row.
    pub fn shortcut(self) -> &'static str {
        match self {
            PaletteAction::SelectTool => "S",
            PaletteAction::WallTool => "W",
            PaletteAction::DoorTool => "D",
            PaletteAction::WindowTool => "N",
            PaletteAction::DimensionTool => "M",
            PaletteAction::LabelTool => "L",
            PaletteAction::MeasurementsTool => "Shift+M",
            PaletteAction::NewPlan => "Ctrl+N",
            PaletteAction::OpenPlan => "Ctrl+O",
            PaletteAction::SavePlan => "Ctrl+S",
            PaletteAction::SavePlanAs => "Ctrl+Shift+S",
            PaletteAction::ExportSheet => "Ctrl+E",
            PaletteAction::ExportDrawingSet => "Ctrl+Shift+E",
            PaletteAction::Undo => "Ctrl+Z",
            PaletteAction::Redo => "Ctrl+Y",
            PaletteAction::DeleteSelection => "Del",
            PaletteAction::DuplicateSelection => "Ctrl+D",
            PaletteAction::SelectAll => "Ctrl+A",
            PaletteAction::ClearSelection => "Esc",
            PaletteAction::ZoomFit => "F",
            PaletteAction::ToggleEndpoint => "E",
            PaletteAction::ToggleMidpoint => "V",
            PaletteAction::ToggleIntersection => "I",
            PaletteAction::TogglePerpendicular => "P",
            PaletteAction::ToggleTangent => "T",
            PaletteAction::ToggleGrid => "G",
            PaletteAction::ToggleOrtho => "O",
            PaletteAction::ToggleUnits => "U",
            PaletteAction::ShowAbout => "",
            PaletteAction::ShowReleaseNotes => "R",
            PaletteAction::CheckForUpdates => "Ctrl+U",
            PaletteAction::ConstructionLineTool => "C",
            PaletteAction::ConstructionRayTool => "Shift+C",
            PaletteAction::ConstructionCircleTool => "Q",
            PaletteAction::ConstructionArcTool => "X",
            PaletteAction::ConstructionVisible => "Shift+V",
            PaletteAction::DeleteConstruction => "Del",
            PaletteAction::AddPerpendicularConstraint => "Ctrl+Shift+P",
            PaletteAction::RemoveConstraint => "Del",
            _ => "",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            PaletteAction::SelectTool
            | PaletteAction::WallTool
            | PaletteAction::DoorTool
            | PaletteAction::WindowTool
            | PaletteAction::DimensionTool
            | PaletteAction::LabelTool
            | PaletteAction::MeasurementsTool
            | PaletteAction::ConstructionLineTool
            | PaletteAction::ConstructionRayTool
            | PaletteAction::ConstructionCircleTool
            | PaletteAction::ConstructionArcTool => "Tools",
            PaletteAction::NewPlan
            | PaletteAction::OpenPlan
            | PaletteAction::SavePlan
            | PaletteAction::SavePlanAs
            | PaletteAction::ExportSheet
            | PaletteAction::ExportDrawingSet => "File",
            PaletteAction::Undo
            | PaletteAction::Redo
            | PaletteAction::DeleteSelection
            | PaletteAction::DuplicateSelection
            | PaletteAction::SelectAll
            | PaletteAction::ClearSelection => "Edit",
            PaletteAction::ZoomFit | PaletteAction::ToggleUnits => "View",
            PaletteAction::ToggleEndpoint
            | PaletteAction::ToggleMidpoint
            | PaletteAction::ToggleIntersection
            | PaletteAction::TogglePerpendicular
            | PaletteAction::ToggleTangent
            | PaletteAction::ToggleGrid
            | PaletteAction::ToggleOrtho => "Snapping",
            PaletteAction::CreateLayer
            | PaletteAction::LayerVisible
            | PaletteAction::LayerLocked
            | PaletteAction::LayerPrintable
            | PaletteAction::AssignSelectionToLayer
            | PaletteAction::DeleteLayer
            | PaletteAction::CreateLayerGroup
            | PaletteAction::RenameLayerGroup
            | PaletteAction::DeleteLayerGroup
            | PaletteAction::AssignSelectionToLayerGroup
            | PaletteAction::SaveLayerState
            | PaletteAction::RestoreLayerState
            | PaletteAction::DeleteLayerState
            | PaletteAction::ConstructionVisible
            | PaletteAction::DeleteConstruction => "Layers",
            PaletteAction::AddPerpendicularConstraint | PaletteAction::RemoveConstraint => {
                "Constraints"
            }
            PaletteAction::SelectBlockInstance => "Blocks",
            PaletteAction::RenameProject
            | PaletteAction::AddStorey
            | PaletteAction::DeleteStorey => "Project",
            PaletteAction::ShowAbout
            | PaletteAction::ShowReleaseNotes
            | PaletteAction::CheckForUpdates => "Help",
        }
    }

    /// True when the action needs values before it can be applied: the palette
    /// opens a form instead of guessing.
    pub fn needs_parameters(self) -> bool {
        matches!(
            self,
            PaletteAction::CreateLayer
                | PaletteAction::LayerVisible
                | PaletteAction::LayerLocked
                | PaletteAction::LayerPrintable
                | PaletteAction::AssignSelectionToLayer
                | PaletteAction::DeleteLayer
                | PaletteAction::CreateLayerGroup
                | PaletteAction::RenameLayerGroup
                | PaletteAction::DeleteLayerGroup
                | PaletteAction::AssignSelectionToLayerGroup
                | PaletteAction::SaveLayerState
                | PaletteAction::RestoreLayerState
                | PaletteAction::DeleteLayerState
                | PaletteAction::RenameProject
                | PaletteAction::AddStorey
                | PaletteAction::DeleteStorey
                | PaletteAction::SelectBlockInstance
        )
    }

    /// True when the action can run in the current app state.
    pub fn is_enabled(self, doc: &Document, selection: &Selection) -> bool {
        let level = doc.project().active_level();
        let has_entities = level.is_some_and(|level| {
            !level.walls.is_empty()
                || !level.openings.is_empty()
                || !level.dimensions.is_empty()
                || !level.labels.is_empty()
        });
        match self {
            PaletteAction::Undo => doc.can_undo(),
            PaletteAction::Redo => doc.can_redo(),
            PaletteAction::DeleteSelection | PaletteAction::DuplicateSelection => {
                !selection.is_empty()
            }
            PaletteAction::SelectAll => has_entities,
            PaletteAction::ClearSelection => !selection.is_empty(),
            PaletteAction::CreateLayer => level.is_some_and(|level| level.layers.len() < 64),
            PaletteAction::LayerVisible
            | PaletteAction::LayerLocked
            | PaletteAction::LayerPrintable
            | PaletteAction::DeleteLayer => {
                level.is_some_and(|level| level.layers.iter().any(|layer| !layer.is_default()))
            }
            PaletteAction::AssignSelectionToLayer => {
                !selection.is_empty() && level.is_some_and(|level| level.layers.len() > 1)
            }
            PaletteAction::CreateLayerGroup => level.is_some(),
            PaletteAction::RenameLayerGroup | PaletteAction::DeleteLayerGroup => {
                level.is_some_and(|level| !level.layer_groups.is_empty())
            }
            PaletteAction::AssignSelectionToLayerGroup => {
                !selection.is_empty() && level.is_some_and(|level| !level.layer_groups.is_empty())
            }
            PaletteAction::SaveLayerState => level.is_some(),
            PaletteAction::RestoreLayerState | PaletteAction::DeleteLayerState => {
                level.is_some_and(|level| !level.layer_states.is_empty())
            }
            PaletteAction::DeleteStorey => doc.project().levels.len() > 1,
            PaletteAction::RemoveConstraint => doc
                .project()
                .active_level()
                .is_some_and(|level| !level.constraints.is_empty()),
            PaletteAction::SelectBlockInstance => doc
                .project()
                .active_level()
                .is_some_and(|level| !level.block_instances.is_empty()),
            PaletteAction::ConstructionVisible | PaletteAction::DeleteConstruction => selection
                .primary()
                .is_some_and(|id| matches!(id, EntityId::Construction(_))),
            _ => true,
        }
    }
}

/// A fuzzy match: how well `target` matched and which characters did.
#[derive(Debug, Clone, PartialEq)]
pub struct FuzzyMatch {
    /// Higher is a better match; zero for an empty query.
    pub score: i32,
    /// Indices into the target that the query covered.
    pub hits: Vec<usize>,
}

impl FuzzyMatch {
    /// The match every row gets when nothing has been typed.
    pub fn plain() -> Self {
        Self {
            score: 0,
            hits: Vec::new(),
        }
    }
}

/// Score `target` against `query`, or `None` when the query is not a
/// case-insensitive subsequence of it.
///
/// Consecutive hits, word starts and early first hits are worth more, so
/// "wall" ranks "Wall tool" above "Drawing set wall note" without any external
/// crate.
pub fn fuzzy_match(query: &str, target: &str) -> Option<FuzzyMatch> {
    let query: Vec<char> = query.trim().to_lowercase().chars().collect();
    if query.is_empty() {
        return Some(FuzzyMatch::plain());
    }
    let target_chars: Vec<char> = target.chars().collect();
    let target_lower: Vec<char> = target.to_lowercase().chars().collect();

    let mut hits = Vec::with_capacity(query.len());
    let mut score = 0;
    let mut search_from = 0;
    for (position, wanted) in query.iter().enumerate() {
        let found = target_lower
            .iter()
            .enumerate()
            .skip(search_from)
            .find(|(_, candidate)| *candidate == wanted)
            .map(|(index, _)| index);
        let index = found?;
        search_from = index + 1;
        hits.push(index);

        score += 1;
        if let Some(previous) = hits.len().checked_sub(2).map(|i| hits[i])
            && index == previous + 1
        {
            // A run of letters is worth more than scattered ones.
            score += 3;
        }
        if index == 0 {
            score += 5;
        } else if is_word_start(target_chars[index - 1], target_chars[index]) {
            score += 4;
        }
        if position == 0 {
            // The sooner the first letter lands, the better.
            score += 3 - (index as i32 / 4).min(3);
        }
    }
    // Shorter labels win a tie, so "Wall tool" beats a longer one containing it.
    score -= (target_chars.len() / 24) as i32;

    Some(FuzzyMatch { score, hits })
}

fn is_word_start(previous: char, current: char) -> bool {
    previous == ' '
        || previous == '-'
        || previous == '/'
        || previous == '('
        || previous == '.'
        || previous.is_lowercase() && current.is_uppercase()
}

/// Split a label into runs of matched and unmatched characters, for highlighting.
fn highlight_chunks(label: &str, hits: &[usize]) -> Vec<(String, bool)> {
    let mut chunks: Vec<(String, bool)> = Vec::new();
    for (index, character) in label.chars().enumerate() {
        let hit = hits.contains(&index);
        match chunks.last_mut() {
            Some(chunk) if chunk.1 == hit => chunk.0.push(character),
            _ => chunks.push((character.to_string(), hit)),
        }
    }
    chunks
}

/// One row of the palette.
#[derive(Debug, Clone)]
struct Row {
    action: PaletteAction,
    recent: bool,
    enabled: bool,
    score: i32,
    /// Indices of the matched characters, for highlighting.
    hits: Vec<usize>,
}

/// The rows to show: recent commands first while the query is empty, then every
/// command the query matches, best match first.
fn visible_rows(palette: &CommandPalette, doc: &Document, selection: &Selection) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    if palette.query.trim().is_empty() {
        for action in palette.recent_newest_first() {
            rows.push(Row {
                action,
                recent: true,
                enabled: action.is_enabled(doc, selection),
                score: 0,
                hits: Vec::new(),
            });
        }
    }
    for action in PaletteAction::ALL {
        if let Some(matched) = fuzzy_match(&palette.query, action.label()) {
            rows.push(Row {
                action,
                recent: false,
                enabled: action.is_enabled(doc, selection),
                score: matched.score,
                hits: matched.hits,
            });
        }
    }
    // A stable sort keeps the category order for equal scores.
    rows.sort_by_key(|a| std::cmp::Reverse(a.score));
    rows
}

/// Paint the palette modal. Nothing runs until a row is activated.
pub fn show(ctx: &egui::Context, app: &mut LintelApp, now: i64) -> Option<egui::ModalResponse<()>> {
    if !app.palette.is_open() {
        return None;
    }

    let modal = egui::Modal::new(egui::Id::new("lintel_command_palette")).show(ctx, |ui| {
        ui.set_width(PALLETTE_WIDTH);
        // Escape steps out of a form before it closes the palette.
        let escape = ui
            .ctx()
            .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if escape {
            if app.palette.pending.is_some() {
                app.palette.pending = None;
            } else {
                ui.close();
            }
            return;
        }
        match app.palette.pending.clone() {
            Some(form) => form_ui(ui, app, form, now),
            None => search_ui(ui, app, now),
        }
    });
    if modal.should_close() {
        app.palette.close();
    }
    Some(modal)
}

/// The results stage: search field, recent commands and the filtered list.
fn search_ui(ui: &mut egui::Ui, app: &mut LintelApp, now: i64) {
    let rows = visible_rows(&app.palette, &app.doc, &app.selection);

    // Keyboard navigation is consumed before the search field is added, so its
    // own cursor never moves while the user is picking a command.
    let mut activate = false;
    ui.ctx().input_mut(|input| {
        if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
            app.palette.selected = step(app.palette.selected, &rows, true);
        }
        if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
            app.palette.selected = step(app.palette.selected, &rows, false);
        }
        if input.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
            activate = true;
        }
    });
    if app.palette.selected >= rows.len() {
        app.palette.selected = 0;
    }

    ui.heading("Command palette");
    ui.label(
        egui::RichText::new("Type to filter · ↑↓ to move · Enter to run · Esc to close")
            .small()
            .color(SPEC.component.text.hint),
    );
    ui.add_space(4.0);
    let search = ui.add(
        egui::TextEdit::singleline(&mut app.palette.query)
            .hint_text("Search commands and tools…")
            .desired_width(PALLETTE_WIDTH - 24.0),
    );
    search.request_focus();
    if search.changed() {
        app.palette.selected = 0;
    }
    ui.add_space(4.0);

    if rows.is_empty() {
        ui.label("No command matches that.");
    }

    // The selected row is kept on screen, or the list would scroll away from
    // under the keyboard.
    let scroll = egui::ScrollArea::vertical()
        .max_height(ROW_HEIGHT * MAX_VISIBLE_ROWS as f32)
        .show(ui, |ui| {
            let mut clicked = None;
            let mut selected_rect = None;
            for (index, row) in rows.iter().enumerate() {
                let response = row_ui(ui, row, index == app.palette.selected);
                if index == app.palette.selected {
                    selected_rect = Some(response.rect);
                }
                if response.clicked() {
                    clicked = Some(row.clone());
                } else if response.hovered() {
                    app.palette.selected = index;
                }
            }
            (clicked, selected_rect)
        });
    if let Some(rect) = scroll.inner.1 {
        ui.scroll_to_rect(rect, None);
    }

    if activate {
        if let Some(row) = rows.get(app.palette.selected) {
            activated(app, row.action, now);
        }
        return;
    }
    if let Some(row) = scroll.inner.0 {
        activated(app, row.action, now);
        return;
    }

    ui.separator();
    ui.label(
        egui::RichText::new(format!(
            "{} of {} commands",
            rows.len(),
            PaletteAction::ALL.len()
        ))
        .small()
        .color(SPEC.component.text.muted),
    );
}

/// Paint one row: highlighted label, then category and shortcut.
fn row_ui(ui: &mut egui::Ui, row: &Row, selected: bool) -> egui::Response {
    let frame = egui::Frame::new()
        .fill(if selected {
            SPEC.component.palette.selected_fill
        } else {
            SPEC.component.palette.unselected_fill
        })
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .stroke(if selected {
            egui::Stroke::new(1.0, SPEC.component.palette.selected_stroke)
        } else {
            egui::Stroke::NONE
        });
    let inner = frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (text, hit) in highlight_chunks(row.action.label(), &row.hits) {
                let colour = if hit {
                    SPEC.component.palette.hit
                } else if row.enabled {
                    SPEC.component.palette.label
                } else {
                    SPEC.component.palette.disabled
                };
                let text = egui::RichText::new(text).color(colour);
                ui.label(if hit { text.strong() } else { text });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if row.recent {
                    ui.label(
                        egui::RichText::new("recent")
                            .small()
                            .color(SPEC.component.palette.recent),
                    );
                }
                if !row.action.shortcut().is_empty() {
                    ui.label(
                        egui::RichText::new(row.action.shortcut())
                            .small()
                            .color(SPEC.component.palette.shortcut),
                    );
                }
                ui.label(
                    egui::RichText::new(row.action.category())
                        .small()
                        .color(SPEC.component.palette.category),
                );
            });
        });
    });
    // A frame is not interactive, so the click is registered against the row
    // rect it just painted.
    ui.interact(
        inner.response.rect,
        egui::Id::new(("palette_row", row.action)),
        egui::Sense::click(),
    )
}

/// The next enabled row after `from`, wrapping around.
fn step(from: usize, rows: &[Row], forward: bool) -> usize {
    if rows.is_empty() {
        return 0;
    }
    let count = rows.len();
    let start = from.min(count - 1);
    for offset in 1..=count {
        let candidate = if forward {
            (start + offset) % count
        } else {
            (start + count - offset % count) % count
        };
        if rows[candidate].enabled {
            return candidate;
        }
    }
    start
}

/// Run an action, or open its parameter form when it needs one.
fn activated(app: &mut LintelApp, action: PaletteAction, now: i64) {
    app.palette.remember(action);
    if !action.is_enabled(&app.doc, &app.selection) {
        return;
    }
    if action.needs_parameters() {
        app.palette.pending = Some(PendingForm::for_action(app, action));
        app.palette.query.clear();
        app.palette.selected = 0;
        return;
    }
    apply_action(app, action, now);
    app.palette.close();
}

/// Apply an action that needs no parameters.
fn apply_action(app: &mut LintelApp, action: PaletteAction, now: i64) {
    match action {
        PaletteAction::SelectTool => app.tool = Tool::Select,
        PaletteAction::WallTool => app.tool = Tool::Wall,
        PaletteAction::DoorTool => app.tool = Tool::Door,
        PaletteAction::WindowTool => app.tool = Tool::Window,
        PaletteAction::DimensionTool => app.tool = Tool::Dimension,
        PaletteAction::LabelTool => app.tool = Tool::Label,
        PaletteAction::MeasurementsTool => app.tool = Tool::Measurements,
        PaletteAction::ConstructionLineTool => app.tool = Tool::ConstructionLine,
        PaletteAction::ConstructionRayTool => app.tool = Tool::ConstructionRay,
        PaletteAction::ConstructionCircleTool => app.tool = Tool::ConstructionCircle,
        PaletteAction::ConstructionArcTool => app.tool = Tool::ConstructionArc,
        PaletteAction::ConstructionVisible => {
            if let Some(EntityId::Construction(id)) = app.selection.primary() {
                let level = app.doc.project().active_level();
                let visible = level
                    .and_then(|l| l.construction_entity(id))
                    .map(|e| !e.visible)
                    .unwrap_or(true);
                let _ = app
                    .doc
                    .apply(Command::SetConstructionVisible { id, visible }, now);
            }
        }
        PaletteAction::DeleteConstruction => {
            if let Some(EntityId::Construction(id)) = app.selection.primary() {
                let _ = app.doc.apply(Command::DeleteConstruction { id }, now);
                app.selection.clear();
            }
        }
        PaletteAction::RemoveConstraint => {
            let level = app.doc.project().active_level();
            if let Some(level) = level
                && !level.constraints.is_empty()
            {
                let index = level.constraints.len() - 1;
                let _ = app.doc.apply(Command::RemoveConstraint { index }, now);
            }
        }
        PaletteAction::AddPerpendicularConstraint => {
            let level = app.doc.project().active_level();
            if let Some(level) = level {
                let wall = level.walls.first().map(|w| w.id);
                let dimension = level.dimensions.first().map(|d| d.id);
                if let (Some(wall_id), Some(dimension_id)) = (wall, dimension) {
                    let constraint = lintel_core::Constraint::PerpendicularDistance {
                        dimension: dimension_id,
                        wall_id,
                        param: 0.5,
                    };
                    let _ = app
                        .doc
                        .apply(Command::AddConstraint { constraint }, now);
                }
            }
        }
        PaletteAction::NewPlan => app.new_plan(),
        PaletteAction::OpenPlan => app.open_plan(now),
        PaletteAction::SavePlan => app.save_plan(now),
        PaletteAction::SavePlanAs => app.save_plan_as(now),
        PaletteAction::ExportSheet => app.export_open = true,
        PaletteAction::ExportDrawingSet => app.export_drawing_set(now),
        PaletteAction::Undo => app.undo_command(now),
        PaletteAction::Redo => app.redo_command(now),
        PaletteAction::DeleteSelection => app.delete_selection(now),
        PaletteAction::DuplicateSelection => app.duplicate_selection(now),
        PaletteAction::SelectAll => app.select_all(),
        PaletteAction::ClearSelection => {
            app.selection.clear();
            app.draft = Draft::default();
        }
        PaletteAction::ZoomFit => app.zoom_to_fit(),
        PaletteAction::ToggleUnits => app.toggle_units(now),
        PaletteAction::ToggleEndpoint => app.snap_modes.toggle(SnapModeKind::Endpoint),
        PaletteAction::ToggleMidpoint => app.snap_modes.toggle(SnapModeKind::Midpoint),
        PaletteAction::ToggleIntersection => app.snap_modes.toggle(SnapModeKind::Intersection),
        PaletteAction::TogglePerpendicular => app.snap_modes.toggle(SnapModeKind::Perpendicular),
        PaletteAction::ToggleTangent => app.snap_modes.toggle(SnapModeKind::Tangent),
        PaletteAction::ToggleGrid => app.snap.grid_enabled = !app.snap.grid_enabled,
        PaletteAction::ToggleOrtho => app.snap.ortho = !app.snap.ortho,
        PaletteAction::ShowAbout => app.showing_about = true,
        PaletteAction::ShowReleaseNotes => app.showing_notes = true,
        PaletteAction::CheckForUpdates => {
            app.start_update_check();
            app.showing_about = true;
        }
        // The parameterised actions never reach here: they open a form first.
        PaletteAction::CreateLayer
        | PaletteAction::LayerVisible
        | PaletteAction::LayerLocked
        | PaletteAction::LayerPrintable
        | PaletteAction::AssignSelectionToLayer
        | PaletteAction::DeleteLayer
        | PaletteAction::CreateLayerGroup
        | PaletteAction::RenameLayerGroup
        | PaletteAction::DeleteLayerGroup
        | PaletteAction::AssignSelectionToLayerGroup
        | PaletteAction::SaveLayerState
        | PaletteAction::RestoreLayerState
        | PaletteAction::DeleteLayerState
        | PaletteAction::RenameProject
        | PaletteAction::AddStorey
        | PaletteAction::DeleteStorey
        // SelectBlockInstance never reaches here: it opens a pick form whose
        // Select buttons set the instance directly (see PendingForm::BlockInstancePick).
        | PaletteAction::SelectBlockInstance => {}
    }
}

/// The linetypes a new layer can start with.
const LINETYPES: [(&str, Linetype); 4] = [
    ("Continuous", Linetype::Continuous),
    (
        "Dashed",
        Linetype::Dashed {
            dash: 6.0,
            gap: 3.0,
        },
    ),
    (
        "Hidden",
        Linetype::Hidden {
            dash: 3.0,
            gap: 1.5,
        },
    ),
    (
        "Center",
        Linetype::Center {
            dash: 12.0,
            gap: 2.0,
        },
    ),
];

/// Stand-in for "the layer this create just made". The shell swaps it for the
/// id the create returns, so the follow-up properties land on the new layer.
pub(crate) const NEW_LAYER_ID: LayerId = LayerId(u64::MAX);

/// A parameter form, shown inside the palette while the user fills it in.
#[derive(Debug, Clone)]
pub(crate) enum PendingForm {
    /// A new layer.
    Layer(LayerForm),
    /// One property of one existing layer.
    LayerPick {
        action: LayerPickAction,
        layer: usize,
        value: bool,
    },
    /// A layer group (create or rename).
    LayerGroupForm(LayerGroupForm),
    /// One property of one existing layer group.
    LayerGroupPick {
        action: LayerGroupPickAction,
        group: usize,
        reassign: bool,
        /// The layer to assign (Assign only).
        layer: usize,
    },
    /// A layer state (save, restore, or delete).
    LayerStatePick {
        action: LayerStatePickAction,
        state: usize,
        /// The name for a new state (Save only).
        name: String,
    },
    /// The project name.
    Project(String),
    /// A new storey.
    Storey { name: String, elevation: f64 },
    /// Pick a block instance on the active level.
    BlockInstancePick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayerGroupPickAction {
    // Pending adoption: the create-group form is not wired to a palette action yet.
    #[allow(dead_code)]
    Create,
    Rename,
    Delete,
    Assign,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayerStatePickAction {
    Save,
    Restore,
    Delete,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct LayerGroupForm {
    name: String,
    parent_group: Option<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct LayerForm {
    name: String,
    colour: String,
    linetype: usize,
    lineweight: f64,
    visible: bool,
    locked: bool,
    printable: bool,
}

impl Default for LayerForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            colour: String::new(),
            linetype: 0,
            lineweight: 0.25,
            visible: true,
            locked: false,
            printable: true,
        }
    }
}

/// Which layer property a picker form changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayerPickAction {
    Visible,
    Locked,
    Printable,
    Assign,
    Delete,
}

impl LayerPickAction {
    fn label(self) -> &'static str {
        match self {
            LayerPickAction::Visible => "Layer visibility",
            LayerPickAction::Locked => "Layer lock",
            LayerPickAction::Printable => "Layer printable",
            LayerPickAction::Assign => "Assign selection to layer",
            LayerPickAction::Delete => "Delete layer",
        }
    }
}

impl LayerGroupPickAction {
    fn label(self) -> &'static str {
        match self {
            LayerGroupPickAction::Create => "Create layer group",
            LayerGroupPickAction::Rename => "Rename layer group",
            LayerGroupPickAction::Delete => "Delete layer group",
            LayerGroupPickAction::Assign => "Assign selection to layer group",
        }
    }
}

impl LayerStatePickAction {
    fn label(self) -> &'static str {
        match self {
            LayerStatePickAction::Save => "Save layer state",
            LayerStatePickAction::Restore => "Restore layer state",
            LayerStatePickAction::Delete => "Delete layer state",
        }
    }
}

impl PendingForm {
    /// A fresh form for `action`, seeded from the current plan.
    pub(crate) fn for_action(app: &LintelApp, action: PaletteAction) -> Self {
        let layer = app.first_assignable_layer_index();
        match action {
            PaletteAction::CreateLayer => PendingForm::Layer(LayerForm::default()),
            PaletteAction::LayerVisible => PendingForm::LayerPick {
                action: LayerPickAction::Visible,
                layer,
                value: true,
            },
            PaletteAction::LayerLocked => PendingForm::LayerPick {
                action: LayerPickAction::Locked,
                layer,
                value: false,
            },
            PaletteAction::LayerPrintable => PendingForm::LayerPick {
                action: LayerPickAction::Printable,
                layer,
                value: true,
            },
            PaletteAction::AssignSelectionToLayer => PendingForm::LayerPick {
                action: LayerPickAction::Assign,
                layer,
                value: true,
            },
            PaletteAction::DeleteLayer => PendingForm::LayerPick {
                action: LayerPickAction::Delete,
                layer,
                value: false,
            },
            PaletteAction::CreateLayerGroup => {
                PendingForm::LayerGroupForm(LayerGroupForm::default())
            }
            PaletteAction::RenameLayerGroup => PendingForm::LayerGroupPick {
                action: LayerGroupPickAction::Rename,
                group: 0,
                reassign: false,
                layer,
            },
            PaletteAction::DeleteLayerGroup => PendingForm::LayerGroupPick {
                action: LayerGroupPickAction::Delete,
                group: 0,
                reassign: true,
                layer,
            },
            PaletteAction::AssignSelectionToLayerGroup => PendingForm::LayerGroupPick {
                action: LayerGroupPickAction::Assign,
                group: 0,
                reassign: false,
                layer,
            },
            PaletteAction::SaveLayerState => PendingForm::LayerStatePick {
                action: LayerStatePickAction::Save,
                state: 0,
                name: String::new(),
            },
            PaletteAction::RestoreLayerState => PendingForm::LayerStatePick {
                action: LayerStatePickAction::Restore,
                state: 0,
                name: String::new(),
            },
            PaletteAction::DeleteLayerState => PendingForm::LayerStatePick {
                action: LayerStatePickAction::Delete,
                state: 0,
                name: String::new(),
            },
            PaletteAction::RenameProject => PendingForm::Project(app.doc.project().name.clone()),
            PaletteAction::SelectBlockInstance => PendingForm::BlockInstancePick,
            _ => PendingForm::Storey {
                name: String::new(),
                elevation: 3000.0,
            },
        }
    }

    fn title(&self) -> &'static str {
        match self {
            PendingForm::Layer(_) => "Create layer",
            PendingForm::LayerPick { action, .. } => action.label(),
            PendingForm::LayerGroupForm(_) => "Create layer group",
            PendingForm::LayerGroupPick { action, .. } => action.label(),
            PendingForm::LayerStatePick { action, .. } => action.label(),
            PendingForm::Project(_) => "Rename project",
            PendingForm::Storey { .. } => "Add storey",
            PendingForm::BlockInstancePick => "Select block instance",
        }
    }
}

/// Render a parameter form. Apply runs the command and returns to the results;
/// Cancel steps back without changing anything. The typed values are stored
/// back each frame, so the form survives as the user types.
fn form_ui(ui: &mut egui::Ui, app: &mut LintelApp, mut form: PendingForm, now: i64) {
    if matches!(form, PendingForm::BlockInstancePick) {
        ui.heading("Select block instance");
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Choose a block instance on the active level.")
                .small()
                .color(SPEC.component.text.hint),
        );
        ui.add_space(4.0);
        let instances: Vec<(BlockId, String, f64, f64)> = app
            .doc
            .project()
            .active_level()
            .map(|level| {
                level
                    .block_instances
                    .iter()
                    .map(|inst| {
                        let name = level
                            .block_def(inst.block_id)
                            .map(|d| d.name.clone())
                            .unwrap_or_else(|| format!("block #{}", inst.block_id.0));
                        (inst.id, name, inst.param.x, inst.param.y)
                    })
                    .collect()
            })
            .unwrap_or_default();
        if instances.is_empty() {
            ui.label("This level has no block instances to select.");
        }
        for (id, name, x, y) in &instances {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} — {} @ ({}, {})",
                    id, name, *x as i64, *y as i64
                ));
                if ui
                    .button("Select")
                    .on_hover_text("Select this block instance for editing in the Inspector.")
                    .clicked()
                {
                    app.select_block_instance(Some(*id));
                    app.palette.pending = None;
                    app.palette.query.clear();
                    app.palette.selected = 0;
                }
            });
        }
        ui.add_space(6.0);
        if ui
            .button("Cancel")
            .on_hover_text("Go back to the command list (Esc)")
            .clicked()
        {
            app.palette.pending = None;
            app.palette.query.clear();
            app.palette.selected = 0;
        }
        return;
    }

    ui.heading(form.title());
    ui.add_space(4.0);

    match &mut form {
        PendingForm::Layer(layer) => layer_form(ui, layer),
        // BlockInstancePick renders and returns above; this arm is required
        // for exhaustiveness but is never reached.
        PendingForm::BlockInstancePick => {}
        PendingForm::LayerPick {
            action,
            layer,
            value,
        } => layer_pick_form(ui, app, *action, layer, value),
        PendingForm::LayerGroupForm(group_form) => layer_group_form(ui, group_form, app),
        PendingForm::LayerGroupPick {
            action,
            group,
            reassign,
            layer,
        } => layer_group_pick_form(ui, app, *action, group, reassign, layer),
        PendingForm::LayerStatePick {
            action,
            state,
            name,
        } => layer_state_pick_form(ui, app, *action, state, name),
        PendingForm::Project(name) => {
            ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text("Project name")
                    .desired_width(PALLETTE_WIDTH - 24.0),
            )
            .request_focus();
        }
        PendingForm::Storey { name, elevation } => {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.add(
                    egui::TextEdit::singleline(name)
                        .hint_text("New storey")
                        .desired_width(200.0),
                )
                .request_focus();
            });
            ui.horizontal(|ui| {
                ui.label("Elevation:");
                ui.add(
                    egui::DragValue::new(elevation)
                        .speed(100.0)
                        .range(-100_000.0..=100_000.0)
                        .suffix(" mm"),
                )
                .on_hover_text("Height of the new storey above the project datum.");
            });
        }
    }

    let commands = form_commands(&form, app);
    let valid = !commands.is_empty();
    ui.add_space(6.0);
    let mut done = false;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                valid,
                egui::Button::new("Apply")
                    .fill(SPEC.component.button.primary_sm.fill)
                    .min_size(SPEC.component.button.primary_sm.min_size)
                    .stroke(egui::Stroke::new(2.0, SPEC.component.button.ring)),
            )
            .on_hover_text(if valid {
                "Run the command"
            } else {
                "Fill in the missing values first"
            })
            .clicked()
        {
            let _ = app.run_commands(commands, now);
            done = true;
        }
        if ui
            .add(
                egui::Button::new("Cancel")
                    .fill(SPEC.component.button.ghost_sm.fill)
                    .min_size(SPEC.component.button.ghost_sm.min_size)
                    .stroke(egui::Stroke::new(2.0, SPEC.component.button.ring)),
            )
            .on_hover_text("Go back to the command list (Esc)")
            .clicked()
        {
            done = true;
        }
    });

    if done {
        app.palette.pending = None;
        app.palette.query.clear();
        app.palette.selected = 0;
    } else {
        app.palette.pending = Some(form);
    }
}

/// The body of the layer forms: name, colour, linetype and lineweight.
fn layer_form(ui: &mut egui::Ui, form: &mut LayerForm) {
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.add(
            egui::TextEdit::singleline(&mut form.name)
                .hint_text("Layer name")
                .desired_width(200.0),
        )
        .request_focus();
    });
    ui.horizontal(|ui| {
        ui.label("Colour:");
        ui.add(
            egui::TextEdit::singleline(&mut form.colour)
                .hint_text("#RRGGBB or blank")
                .desired_width(120.0),
        )
        .on_hover_text("Optional layer colour; blank uses the default ink.");
        if !form.colour.trim().is_empty() {
            let ok = Rgb::from_hex(form.colour.trim()).is_some();
            let text = if ok { "ok" } else { "bad hex" };
            let colour = if ok {
                SPEC.component.text.success
            } else {
                SPEC.component.text.error
            };
            ui.label(egui::RichText::new(text).small().color(colour));
        }
    });
    ui.horizontal(|ui| {
        ui.label("Linetype:");
        let selected = LINETYPES
            .get(form.linetype)
            .map_or("Continuous", |(label, _)| *label);
        egui::ComboBox::from_id_salt("palette_layer_linetype")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (index, (label, _)) in LINETYPES.iter().enumerate() {
                    if ui
                        .selectable_label(index == form.linetype, *label)
                        .clicked()
                    {
                        form.linetype = index;
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Lineweight:");
        ui.add(
            egui::DragValue::new(&mut form.lineweight)
                .speed(0.05)
                .range(0.05..=5.0)
                .suffix(" mm"),
        )
        .on_hover_text("Plotted linewidth in millimetres (0.05–5).");
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut form.visible, "Visible")
            .on_hover_text("Hidden layers are neither drawn nor picked.");
        ui.checkbox(&mut form.locked, "Locked")
            .on_hover_text("A locked layer is drawn but cannot be edited.");
        ui.checkbox(&mut form.printable, "Printable")
            .on_hover_text("Printable layers reach the exported sheet.");
    });
}

/// The body of the layer picker forms: one layer, and a value where it needs one.
fn layer_pick_form(
    ui: &mut egui::Ui,
    app: &LintelApp,
    action: LayerPickAction,
    layer: &mut usize,
    value: &mut bool,
) {
    let layers = app.layer_labels();
    if layers.is_empty() {
        ui.label("This level has no layer to change.");
        return;
    }
    *layer = (*layer).min(layers.len() - 1);

    ui.horizontal(|ui| {
        ui.label("Layer:");
        let selected = layers
            .get(*layer)
            .map_or("", |(_, name)| name.as_str())
            .to_string();
        egui::ComboBox::from_id_salt("palette_layer_pick")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (index, (id, name)) in layers.iter().enumerate() {
                    let deletable = *id != LayerId::DEFAULT;
                    let text = if deletable {
                        name.clone()
                    } else {
                        format!("{name} (protected)")
                    };
                    if ui
                        .selectable_label(index == *layer, text)
                        .on_hover_text(if deletable {
                            "Choose this layer"
                        } else {
                            "The default layer always exists and cannot be deleted"
                        })
                        .clicked()
                    {
                        *layer = index;
                    }
                }
            });
    });

    match action {
        LayerPickAction::Visible | LayerPickAction::Locked | LayerPickAction::Printable => {
            let on_label = match action {
                LayerPickAction::Visible => "Visible",
                LayerPickAction::Locked => "Locked",
                _ => "Printable",
            };
            ui.horizontal(|ui| {
                ui.radio_value(value, true, on_label);
                ui.radio_value(value, false, format!("Not {on_label}"));
            });
        }
        LayerPickAction::Assign => {
            ui.label(
                egui::RichText::new(format!("{} selected", app.selection.len()))
                    .small()
                    .color(SPEC.component.text.hint),
            );
        }
        LayerPickAction::Delete => {
            if layers
                .get(*layer)
                .is_some_and(|(id, _)| *id == LayerId::DEFAULT)
            {
                ui.label(
                    egui::RichText::new("The default layer cannot be deleted.")
                        .small()
                        .color(SPEC.component.text.error),
                );
            }
        }
    }
}

/// The body of the layer group create/rename form: name and parent group.
fn layer_group_form(ui: &mut egui::Ui, form: &mut LayerGroupForm, app: &LintelApp) {
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.add(
            egui::TextEdit::singleline(&mut form.name)
                .hint_text("Group name")
                .desired_width(200.0),
        )
        .request_focus();
    });
    let level = app.doc.project().active_level();
    if let Some(level) = level {
        let groups: Vec<(LayerGroupId, String)> = level
            .layer_groups
            .iter()
            .map(|g| (g.id, g.name.clone()))
            .collect();
        if !groups.is_empty() {
            ui.horizontal(|ui| {
                ui.label("Parent group:");
                let selected = form
                    .parent_group
                    .and_then(|idx| groups.get(idx))
                    .map_or("None (top level)".to_string(), |(_, name)| name.clone());
                egui::ComboBox::from_id_salt("palette_layer_group_parent")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(form.parent_group.is_none(), "None (top level)")
                            .clicked()
                        {
                            form.parent_group = None;
                        }
                        for (index, (_, name)) in groups.iter().enumerate() {
                            if ui
                                .selectable_label(form.parent_group == Some(index), name)
                                .clicked()
                            {
                                form.parent_group = Some(index);
                            }
                        }
                    });
            });
        }
    }
}

/// The body of the layer group picker forms: one group, and options where needed.
fn layer_group_pick_form(
    ui: &mut egui::Ui,
    app: &LintelApp,
    action: LayerGroupPickAction,
    group: &mut usize,
    reassign: &mut bool,
    layer: &mut usize,
) {
    let level = app.doc.project().active_level();
    let Some(level) = level else {
        ui.label("No active level.");
        return;
    };
    let groups = level.layer_groups_in_order();
    if groups.is_empty() {
        ui.label("This level has no layer groups.");
        return;
    }
    *group = (*group).min(groups.len() - 1);

    ui.horizontal(|ui| {
        ui.label("Group:");
        let selected = groups
            .get(*group)
            .map_or("", |g| g.name.as_str())
            .to_string();
        egui::ComboBox::from_id_salt("palette_layer_group_pick")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (index, g) in groups.iter().enumerate() {
                    if ui.selectable_label(index == *group, &g.name).clicked() {
                        *group = index;
                    }
                }
            });
    });

    match action {
        LayerGroupPickAction::Create => {
            // Create uses layer_group_form instead
        }
        LayerGroupPickAction::Rename => {
            // Rename will use the name from the group form
        }
        LayerGroupPickAction::Delete => {
            ui.horizontal(|ui| {
                ui.label("Reassign children to parent group:");
                ui.checkbox(reassign, "");
            })
            .response
            .on_hover_text("If unchecked, child groups become top-level groups.");
        }
        LayerGroupPickAction::Assign => {
            // Pick the layer whose membership changes.
            let layers = app.layer_labels();
            if layers.is_empty() {
                ui.label("This level has no layer to assign.");
                return;
            }
            *layer = (*layer).min(layers.len() - 1);
            ui.horizontal(|ui| {
                ui.label("Layer:");
                let selected = layers
                    .get(*layer)
                    .map_or("", |(_, name)| name.as_str())
                    .to_string();
                egui::ComboBox::from_id_salt("palette_layer_group_layer_pick")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        for (index, (_, name)) in layers.iter().enumerate() {
                            if ui.selectable_label(index == *layer, name).clicked() {
                                *layer = index;
                            }
                        }
                    });
            });
        }
    }
}

/// The body of the layer state picker forms: one state.
fn layer_state_pick_form(
    ui: &mut egui::Ui,
    app: &LintelApp,
    action: LayerStatePickAction,
    state: &mut usize,
    name: &mut String,
) {
    let level = app.doc.project().active_level();
    let Some(level) = level else {
        ui.label("No active level.");
        return;
    };
    let states = &level.layer_states;
    if states.is_empty() {
        ui.label("This level has no saved layer states.");
        return;
    }
    *state = (*state).min(states.len() - 1);

    ui.horizontal(|ui| {
        ui.label("State:");
        let selected = states
            .get(*state)
            .map_or("", |s| s.name.as_str())
            .to_string();
        egui::ComboBox::from_id_salt("palette_layer_state_pick")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (index, s) in states.iter().enumerate() {
                    if ui.selectable_label(index == *state, &s.name).clicked() {
                        *state = index;
                    }
                }
            });
    });

    if matches!(action, LayerStatePickAction::Save) {
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text("State name")
                    .desired_width(200.0),
            )
            .request_focus();
        });
    }
}

/// The commands a completed form runs, or an empty list while it is not
/// fillable yet.
fn form_commands(form: &PendingForm, app: &LintelApp) -> Vec<Command> {
    match form {
        PendingForm::Layer(layer) => {
            let name = layer.name.trim();
            if name.is_empty() {
                return Vec::new();
            }
            if !layer.colour.trim().is_empty() && Rgb::from_hex(layer.colour.trim()).is_none() {
                return Vec::new();
            }
            let linetype = LINETYPES
                .get(layer.linetype)
                .map_or(Linetype::Continuous, |(_, kind)| *kind);
            // A new layer is created with the defaults and then corrected, so
            // it can be born hidden, locked or non-printing.
            let mut commands = vec![Command::CreateLayer {
                name: name.to_string(),
                color: Rgb::from_hex(layer.colour.trim()),
                linetype,
                lineweight_mm: layer.lineweight,
            }];
            if !layer.visible {
                commands.push(Command::SetLayerProperty {
                    layer_id: NEW_LAYER_ID,
                    property: LayerProperty::Visible(false),
                });
            }
            if layer.locked {
                commands.push(Command::SetLayerProperty {
                    layer_id: NEW_LAYER_ID,
                    property: LayerProperty::Locked(true),
                });
            }
            if !layer.printable {
                commands.push(Command::SetLayerProperty {
                    layer_id: NEW_LAYER_ID,
                    property: LayerProperty::Printable(false),
                });
            }
            commands
        }
        PendingForm::LayerPick {
            action,
            layer,
            value,
        } => {
            let layers = app.layer_labels();
            let Some((id, _)) = layers.get(*layer) else {
                return Vec::new();
            };
            let id = *id;
            match action {
                LayerPickAction::Visible => vec![Command::SetLayerProperty {
                    layer_id: id,
                    property: LayerProperty::Visible(*value),
                }],
                LayerPickAction::Locked => vec![Command::SetLayerProperty {
                    layer_id: id,
                    property: LayerProperty::Locked(*value),
                }],
                LayerPickAction::Printable => vec![Command::SetLayerProperty {
                    layer_id: id,
                    property: LayerProperty::Printable(*value),
                }],
                LayerPickAction::Assign => {
                    if id == LayerId::DEFAULT {
                        return Vec::new();
                    }
                    app.selection
                        .primary()
                        .and_then(selector_for)
                        .map(|entity| {
                            vec![Command::AssignEntityToLayer {
                                entity,
                                layer_id: id,
                            }]
                        })
                        .unwrap_or_default()
                }
                LayerPickAction::Delete => {
                    if id == LayerId::DEFAULT {
                        return Vec::new();
                    }
                    vec![Command::DeleteLayer { layer_id: id }]
                }
            }
        }
        PendingForm::LayerGroupForm(group_form) => {
            let name = group_form.name.trim();
            if name.is_empty() {
                return Vec::new();
            }
            let parent_id = if let Some(parent_idx) = group_form.parent_group {
                // The dropdown indexes `layer_groups` in table order — the
                // same order `layer_group_form` rendered — so resolve here
                // against that order too, not the display order.
                let level = app.doc.project().active_level();
                level
                    .as_ref()
                    .and_then(|l| l.layer_groups.get(parent_idx))
                    .map(|g| g.id)
            } else {
                None
            };
            vec![Command::CreateLayerGroup {
                name: name.to_string(),
                parent: parent_id,
            }]
        }
        PendingForm::LayerGroupPick {
            action,
            group,
            reassign,
            layer,
        } => {
            let level = app.doc.project().active_level();
            let Some(level) = level else {
                return Vec::new();
            };
            let groups = level.layer_groups_in_order();
            let Some(group_ref) = groups.get(*group) else {
                return Vec::new();
            };
            let group_id = group_ref.id;
            match action {
                LayerGroupPickAction::Rename => {
                    // Rename needs a name input the pick form does not carry;
                    // the layer table covers renames, so the palette picker
                    // only offers delete and assign.
                    Vec::new()
                }
                LayerGroupPickAction::Delete => vec![Command::DeleteLayerGroup {
                    group_id,
                    reassign_children: *reassign,
                }],
                LayerGroupPickAction::Assign => {
                    let layers = app.layer_labels();
                    let Some((layer_id, _)) = layers.get(*layer) else {
                        return Vec::new();
                    };
                    vec![Command::AssignLayerToGroup {
                        layer_id: *layer_id,
                        group_id: Some(group_id),
                    }]
                }
                LayerGroupPickAction::Create => Vec::new(), // handled by LayerGroupForm
            }
        }
        PendingForm::LayerStatePick {
            action,
            state,
            name,
        } => {
            let level = app.doc.project().active_level();
            let Some(level) = level else {
                return Vec::new();
            };
            let states = &level.layer_states;
            match action {
                LayerStatePickAction::Save => {
                    let name = name.trim();
                    if name.is_empty() {
                        return Vec::new();
                    }
                    vec![Command::SaveLayerState {
                        name: name.to_string(),
                    }]
                }
                LayerStatePickAction::Restore => {
                    let Some(state_ref) = states.get(*state) else {
                        return Vec::new();
                    };
                    vec![Command::RestoreLayerState {
                        name: state_ref.name.clone(),
                    }]
                }
                LayerStatePickAction::Delete => {
                    let Some(state_ref) = states.get(*state) else {
                        return Vec::new();
                    };
                    vec![Command::DeleteLayerState {
                        name: state_ref.name.clone(),
                    }]
                }
            }
        }
        PendingForm::BlockInstancePick => Vec::new(),
        PendingForm::Project(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Vec::new();
            }
            vec![Command::RenameProject {
                name: name.to_string(),
            }]
        }
        PendingForm::Storey { name, elevation } => {
            let name = name.trim();
            if name.is_empty() {
                return Vec::new();
            }
            vec![Command::AddLevel {
                name: name.to_string(),
                elevation: *elevation,
            }]
        }
    }
}

/// The domain selector for a canvas pick, so a selection can be assigned.
///
/// A construction guide has no selector — it is not layered — so assigning the
/// most recent pick does nothing for one.
fn selector_for(id: EntityId) -> Option<EntitySelector> {
    match id {
        EntityId::Wall(id) => Some(EntitySelector::Wall(id)),
        EntityId::Opening(id) => Some(EntitySelector::Opening(id)),
        EntityId::Dimension(id) => Some(EntitySelector::Dimension(id)),
        EntityId::Label(id) => Some(EntitySelector::Label(id)),
        EntityId::Construction(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_query_matches_everything_without_highlighting() {
        let matched = fuzzy_match("", "Wall tool").expect("empty query matches");
        assert_eq!(matched.score, 0);
        assert!(matched.hits.is_empty());
    }

    #[test]
    fn a_query_that_is_not_a_subsequence_does_not_match() {
        assert_eq!(fuzzy_match("zzz", "Wall tool"), None);
        assert_eq!(fuzzy_match("lwa", "Wall tool"), None, "order matters");
    }

    #[test]
    fn matching_ignores_case() {
        let matched = fuzzy_match("WALL", "Wall tool").expect("case-insensitive");
        assert_eq!(matched.hits, vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_consecutive_run_beats_scattered_letters() {
        let query = "port";
        let consecutive = fuzzy_match(query, "Export sheet").expect("matches");
        // "Support" has "port" scattered: p at 2, o at 4 (gap), r at 5, t at 6
        let scattered = fuzzy_match(query, "Support").expect("matches");
        assert!(
            consecutive.score > scattered.score,
            "consecutive {} should beat scattered {}",
            consecutive.score,
            scattered.score
        );
    }

    #[test]
    fn a_word_start_ranks_a_label_above_a_buried_hit() {
        let word_start = fuzzy_match("es", "Export sheet").expect("matches");
        let buried = fuzzy_match("es", "Layer notes").expect("matches");
        assert!(word_start.score > buried.score);
    }

    #[test]
    fn a_shorter_label_wins_a_tie() {
        let short = fuzzy_match("a", "A").expect("matches");
        let long = fuzzy_match("a", "A very very very very long label").expect("matches");
        assert!(short.score > long.score);
    }

    #[test]
    fn highlights_group_runs_of_matched_characters() {
        let matched = fuzzy_match("walt", "Wall tool").expect("matches");
        let chunks = highlight_chunks("Wall tool", &matched.hits);
        // "walt" matches W(0), a(1), l(2), t(5) -> "Wal" run then "t"
        assert_eq!(chunks[0], ("Wal".to_string(), true));
        assert!(chunks.iter().any(|(text, hit)| text == "t" && *hit));
        assert!(chunks.iter().any(|(text, hit)| text == "l " && !*hit));
    }

    #[test]
    fn every_action_is_named_and_grouped() {
        let mut labels = Vec::new();
        for action in PaletteAction::ALL {
            assert!(!action.label().is_empty(), "{action:?} needs a label");
            assert!(!action.category().is_empty());
            // Every action is keyboard-reachable or opens a parameter form,
            // except About: it is menu-reachable (Help ▸ About Lintel…) and
            // `?` is not a typeable egui key, so it carries no hint.
            let menu_only = matches!(action, PaletteAction::ShowAbout);
            assert!(
                !action.shortcut().is_empty() || action.needs_parameters() || menu_only,
                "{action:?} needs a wired shortcut, a parameter form or a menu path"
            );
            labels.push(action.label());
        }
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), PaletteAction::ALL.len(), "labels are unique");
    }

    #[test]
    fn palette_shortcuts_are_unique() {
        let mut shortcuts: Vec<&str> = Vec::new();
        for action in PaletteAction::ALL {
            let s = action.shortcut();
            // `Del` is context-dependent by design: whichever selection kind
            // exists (entity, construction or constraint) is what it deletes,
            // so several actions may share the hint.
            if !s.is_empty() && s != "Del" {
                shortcuts.push(s);
            }
        }
        let total = shortcuts.len();
        shortcuts.sort_unstable();
        shortcuts.dedup();
        assert_eq!(shortcuts.len(), total, "shortcut hints must be unique");
    }

    #[test]
    fn the_layer_group_create_form_refuses_blank_names_and_emits_the_command() {
        let app = LintelApp::build();
        let blank = LayerGroupForm {
            name: "   ".to_string(),
            parent_group: None,
        };
        assert!(
            form_commands(&PendingForm::LayerGroupForm(blank), &app).is_empty(),
            "a blank group name emits nothing"
        );
        let form = LayerGroupForm {
            name: "Furniture".to_string(),
            parent_group: None,
        };
        let commands = form_commands(&PendingForm::LayerGroupForm(form), &app);
        assert_eq!(commands.len(), 1);
        assert_eq!(
            commands[0],
            Command::CreateLayerGroup {
                name: "Furniture".to_string(),
                parent: None,
            }
        );
    }

    #[test]
    fn the_layer_group_create_form_resolves_a_parent_group() {
        let mut app = LintelApp::build();
        let now = 0;
        app.doc
            .apply(
                Command::CreateLayerGroup {
                    name: "Shell".to_string(),
                    parent: None,
                },
                now,
            )
            .expect("create parent group");
        let app = app;
        let parent_id = app
            .doc
            .project()
            .active_level()
            .expect("level")
            .layer_groups[0]
            .id;
        let form = LayerGroupForm {
            name: "Walls".to_string(),
            parent_group: Some(0),
        };
        let commands = form_commands(&PendingForm::LayerGroupForm(form), &app);
        assert_eq!(commands.len(), 1);
        assert_eq!(
            commands[0],
            Command::CreateLayerGroup {
                name: "Walls".to_string(),
                parent: Some(parent_id),
            }
        );
    }

    #[test]
    fn the_layer_group_delete_form_emits_delete_with_the_reassign_choice() {
        let mut app = LintelApp::build();
        let now = 0;
        app.doc
            .apply(
                Command::CreateLayerGroup {
                    name: "Old".to_string(),
                    parent: None,
                },
                now,
            )
            .expect("create group");
        let app = app;
        for reassign in [false, true] {
            let form = PendingForm::LayerGroupPick {
                action: LayerGroupPickAction::Delete,
                group: 0,
                reassign,
                layer: 0,
            };
            let commands = form_commands(&form, &app);
            assert_eq!(commands.len(), 1);
            assert_eq!(
                commands[0],
                Command::DeleteLayerGroup {
                    group_id: form_group_id(&app, 0),
                    reassign_children: reassign,
                }
            );
        }
    }

    #[test]
    fn the_layer_group_assign_form_targets_the_chosen_layer() {
        let mut app = LintelApp::build();
        let now = 0;
        app.doc
            .apply(
                Command::CreateLayerGroup {
                    name: "Furniture".to_string(),
                    parent: None,
                },
                now,
            )
            .expect("create group");
        app.doc
            .apply(
                Command::CreateLayer {
                    name: "Chairs".to_string(),
                    color: None,
                    linetype: Linetype::Continuous,
                    lineweight_mm: 0.25,
                },
                now,
            )
            .expect("create layer");
        let app = app;
        let layer_id = app.doc.project().active_level().expect("level").layers[1].id;
        let form = PendingForm::LayerGroupPick {
            action: LayerGroupPickAction::Assign,
            group: 0,
            reassign: false,
            layer: 1,
        };
        let commands = form_commands(&form, &app);
        assert_eq!(commands.len(), 1);
        assert_eq!(
            commands[0],
            Command::AssignLayerToGroup {
                layer_id,
                group_id: Some(form_group_id(&app, 0)),
            }
        );
    }

    #[test]
    fn the_layer_state_forms_validate_names_and_emit_the_right_commands() {
        let mut app = LintelApp::build();
        let now = 0;
        app.doc
            .apply(
                Command::SaveLayerState {
                    name: "All Visible".to_string(),
                },
                now,
            )
            .expect("save a state");
        let app = app;

        // Save: blank name emits nothing, a name emits the save command.
        let mut save = PendingForm::LayerStatePick {
            action: LayerStatePickAction::Save,
            state: 0,
            name: "  ".to_string(),
        };
        assert!(form_commands(&save, &app).is_empty(), "blank save name");
        save = PendingForm::LayerStatePick {
            action: LayerStatePickAction::Save,
            state: 0,
            name: "Furniture plan".to_string(),
        };
        assert_eq!(
            form_commands(&save, &app),
            vec![Command::SaveLayerState {
                name: "Furniture plan".to_string(),
            }]
        );

        // Restore and delete reuse the picked state's name.
        let restore = PendingForm::LayerStatePick {
            action: LayerStatePickAction::Restore,
            state: 0,
            name: String::new(),
        };
        assert_eq!(
            form_commands(&restore, &app),
            vec![Command::RestoreLayerState {
                name: "All Visible".to_string(),
            }]
        );
        let delete = PendingForm::LayerStatePick {
            action: LayerStatePickAction::Delete,
            state: 0,
            name: String::new(),
        };
        assert_eq!(
            form_commands(&delete, &app),
            vec![Command::DeleteLayerState {
                name: "All Visible".to_string(),
            }]
        );
    }

    #[test]
    fn the_layer_group_and_state_palette_actions_enable_and_disable_with_the_level() {
        let app = LintelApp::build();
        // A fresh document has no groups or states yet.
        assert!(!PaletteAction::RenameLayerGroup.is_enabled(&app.doc, &app.selection));
        assert!(!PaletteAction::DeleteLayerGroup.is_enabled(&app.doc, &app.selection));
        assert!(!PaletteAction::AssignSelectionToLayerGroup.is_enabled(&app.doc, &app.selection));
        assert!(!PaletteAction::RestoreLayerState.is_enabled(&app.doc, &app.selection));
        assert!(!PaletteAction::DeleteLayerState.is_enabled(&app.doc, &app.selection));
        // Creating a group or a state is always possible on a level.
        assert!(PaletteAction::CreateLayerGroup.is_enabled(&app.doc, &app.selection));
        assert!(PaletteAction::SaveLayerState.is_enabled(&app.doc, &app.selection));
    }

    /// The id of the group at display-order position `index`.
    fn form_group_id(app: &LintelApp, index: usize) -> lintel_core::ids::LayerGroupId {
        app.doc
            .project()
            .active_level()
            .expect("level")
            .layer_groups_in_order()[index]
            .id
    }
}
