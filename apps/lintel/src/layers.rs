//! Layers panel content (v0.22.1, T-227).
//!
//! Full hierarchical layer table: groups (collapsible) → layers, with
//! visibility, lock, name, colour, linetype, lineweight and printability.
//! Every colour comes from `crate::theme` tokens — no hardcoded colours
//! (guide II.30.6).

use crate::theme::SPEC;
use eframe::egui;
use lintel_core::{
    Command, LayerGroupId, LayerId, LayerProperty, Linetype, Rgb, layer::Layer as CoreLayer,
};

/// Which UI element (if any) is being inline-edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditTarget {
    /// Editing a layer's name. `layer_id` is the layer.
    LayerName(LayerId),
    /// Editing a group's name. `group_id` is the group.
    GroupName(LayerGroupId),
}

/// Which row of the layer table is selected (T-227h). One row at a time;
/// the panel's keyboard shortcuts act on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerRow {
    Layer(LayerId),
    Group(LayerGroupId),
}

pub fn layers_panel(ui: &mut egui::Ui, app: &mut crate::LintelApp, now: i64) {
    // Clone level data out of `app` before entering the egui closure, so the
    // closure can mutate `app` (via `app.doc.apply()`) without borrow conflicts.
    let (groups, group_order, layers, layer_count) = {
        let level = app.doc.project().active_level().expect("level");
        (
            level.layer_groups.clone(),
            level.layer_group_order.clone(),
            level.layers.clone(),
            level.layers.len(),
        )
    };

    if layer_count == 0 {
        render_empty_state(ui, app);
        if let Some(layer_id) = app.layer_colour_picker {
            render_colour_picker(ui, app, layer_id, now);
        }
        return;
    }

    // Build a layer lookup from the cloned data.
    let layer_map: std::collections::HashMap<lintel_core::LayerId, &CoreLayer> =
        layers.iter().map(|l| (l.id, l)).collect();

    // Panel-scoped keyboard shortcuts (T-227h): Space toggles visibility,
    // K toggles lock, F2 renames, Del deletes (through the palette's
    // pick-and-confirm form), Shift+G groups the selected layer.
    handle_layer_shortcuts(ui, app, now, &layers);

    ui.vertical(|ui| {
        ui.heading("Layers");
        ui.separator();

        render_table_header(ui);
        ui.separator();

        // Render groups (respecting layer_group_order).
        for group_id in &group_order {
            if let Some(group) = groups.iter().find(|g| g.id == *group_id) {
                render_group_row(ui, app, group, &layer_map, now);
            }
        }

        // Render ungrouped layers.
        let ungrouped: Vec<&CoreLayer> = layers
            .iter()
            .filter(|l| {
                !group_order
                    .iter()
                    .any(|_gid| groups.iter().any(|g| g.layer_ids.contains(&l.id)))
            })
            .collect();

        if !ungrouped.is_empty() {
            render_ungrouped_header(ui);
            for layer in ungrouped {
                render_layer_row(ui, app, layer, now);
            }
        }

        ui.separator();
        render_footer(ui, app);
    });

    // Colour picker window must be outside `ui.vertical` to avoid nested
    // mutable borrows of `app`.
    if let Some(layer_id) = app.layer_colour_picker {
        render_colour_picker(ui, app, layer_id, now);
    }
}

/// Render the empty-state placeholder with a Create Layer button.
fn render_empty_state(ui: &mut egui::Ui, app: &mut crate::LintelApp) {
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        ui.label(
            egui::RichText::new("No layers yet — create a layer to start")
                .small()
                .color(SPEC.component.text.muted),
        );
        ui.add_space(8.0);
        let btn = egui::Button::new("Create Layer").min_size(egui::vec2(100.0, 28.0));
        let resp = ui.add(btn).on_hover_text("Add the first drawing layer");
        if resp.clicked() {
            let _ = app.doc.apply(
                Command::CreateLayer {
                    name: "Layer 1".to_string(),
                    color: None,
                    linetype: Linetype::Continuous,
                    lineweight_mm: 0.25,
                },
                now_epoch_s(),
            );
            app.persist_settings();
        }
        ui.add_space(24.0);
    });
}

/// Render the table header row.
fn render_table_header(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.label("Vis");
            ui.label("Lock");
            ui.label(egui::RichText::new("Name").strong());
            ui.label(egui::RichText::new("Colour").strong());
            ui.label(egui::RichText::new("Linetype").strong());
            ui.label(egui::RichText::new("Lineweight").strong());
            ui.label(egui::RichText::new("Print").strong());
        });
    });
}

/// Render a collapsible group row with its layers inside.
fn render_group_row(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    group: &lintel_core::LayerGroup,
    layer_map: &std::collections::HashMap<lintel_core::LayerId, &CoreLayer>,
    now: i64,
) {
    let group_name = group.name.clone();
    let selected = app.layer_selection == Some(LayerRow::Group(group.id));
    let mut header_text = egui::RichText::new(&group_name).strong();
    if selected {
        header_text = header_text.underline();
    }

    let response = egui::CollapsingHeader::new(header_text)
        .default_open(!group.is_collapsed)
        .show(ui, |ui| {
            ui.indent("layers_group", |ui| {
                for layer_id in &group.layer_ids {
                    if let Some(layer) = layer_map.get(layer_id) {
                        render_layer_row(ui, app, layer, now);
                    }
                }
            });
        });
    // Clicking a group header selects it as well as toggling it.
    if response.header_response.clicked() {
        app.layer_selection = Some(LayerRow::Group(group.id));
    }

    // Inline group name editing.
    if app.layer_edit_target == Some(EditTarget::GroupName(group.id)) {
        render_group_name_editor(ui, app, group.id, &group_name, now);
    }
}

/// Render inline name editor for a group.
fn render_group_name_editor(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    group_id: LayerGroupId,
    current_name: &str,
    now: i64,
) {
    let mut name = current_name.to_string();
    let resp = ui.text_edit_singleline(&mut name);
    if resp.lost_focus() || ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
        if !name.trim().is_empty() && name != current_name {
            let _ = app.doc.apply(
                Command::RenameLayerGroup {
                    group_id,
                    name: name.clone(),
                },
                now,
            );
        }
        app.layer_edit_target = None;
        app.persist_settings();
    } else if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        app.layer_edit_target = None;
    }
    resp.request_focus();
}

/// Render a single layer row.
fn render_layer_row(ui: &mut egui::Ui, app: &mut crate::LintelApp, layer: &CoreLayer, now: i64) {
    let mut visible = layer.visible;
    let mut locked = layer.locked;
    let mut printable = layer.printable;
    let default_rgb = Rgb::new(
        SPEC.component.text.primary.r(),
        SPEC.component.text.primary.g(),
        SPEC.component.text.primary.b(),
    );
    let color = layer.color.unwrap_or(default_rgb);
    let linetype_label = layer.linetype.label();
    let lineweight = layer.lineweight_mm;

    // Inline name editing.
    let editing_name = app.layer_edit_target == Some(EditTarget::LayerName(layer.id));

    ui.horizontal(|ui| {
        // Visibility toggle.
        let vis_btn = egui::Button::new(egui::RichText::new(if visible { "👁" } else { "🙈" }))
            .fill(egui::Color32::TRANSPARENT)
            .min_size(egui::vec2(24.0, 24.0));
        let vis_resp = ui
            .add(vis_btn)
            .on_hover_text(if visible { "Visible" } else { "Hidden" });
        if vis_resp.clicked() {
            visible = !visible;
            let _ = app.doc.apply(
                Command::SetLayerProperty {
                    layer_id: layer.id,
                    property: LayerProperty::Visible(visible),
                },
                now,
            );
            app.persist_settings();
        }
        ui.label(if visible { "✓" } else { "✗" })
            .on_hover_text(if visible { "Visible" } else { "Hidden" });

        // Lock toggle.
        let lock_btn = egui::Button::new(egui::RichText::new(if locked { "🔒" } else { "🔓" }))
            .fill(egui::Color32::TRANSPARENT)
            .min_size(egui::vec2(24.0, 24.0));
        let lock_resp = ui
            .add(lock_btn)
            .on_hover_text(if locked { "Locked" } else { "Unlocked" });
        if lock_resp.clicked() {
            locked = !locked;
            let _ = app.doc.apply(
                Command::SetLayerProperty {
                    layer_id: layer.id,
                    property: LayerProperty::Locked(locked),
                },
                now,
            );
            app.persist_settings();
        }
        ui.label(if locked { "🔒" } else { "—" });

        // Name (editable or label).
        if editing_name {
            let mut name = layer.name.clone();
            let resp = ui.text_edit_singleline(&mut name);
            if resp.lost_focus() || ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
                if !name.trim().is_empty() && name != layer.name {
                    let _ = app.doc.apply(
                        Command::SetLayerProperty {
                            layer_id: layer.id,
                            property: LayerProperty::Name(name.clone()),
                        },
                        now,
                    );
                }
                app.layer_edit_target = None;
                app.persist_settings();
            } else if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                app.layer_edit_target = None;
            }
            resp.request_focus();
        } else {
            let selected = app.layer_selection == Some(LayerRow::Layer(layer.id));
            let mut name_label = egui::RichText::new(&layer.name);
            if selected {
                name_label = name_label.underline();
            }
            let name_label = name_label.color(if locked {
                egui::Color32::from_rgb(
                    SPEC.component.text.muted.r(),
                    SPEC.component.text.muted.g(),
                    SPEC.component.text.muted.b(),
                )
            } else {
                egui::Color32::from_rgb(
                    SPEC.component.text.primary.r(),
                    SPEC.component.text.primary.g(),
                    SPEC.component.text.primary.b(),
                )
            });
            let name_btn = egui::Button::new(name_label)
                .fill(egui::Color32::TRANSPARENT)
                .min_size(egui::vec2(0.0, 24.0));
            let name_resp = ui
                .add(name_btn)
                .on_hover_text("Click to select, double-click or F2 to rename");
            if name_resp.clicked() {
                app.layer_selection = Some(LayerRow::Layer(layer.id));
            }
            if name_resp.double_clicked() {
                app.layer_edit_target = Some(EditTarget::LayerName(layer.id));
            }
        }

        ui.separator();

        // Colour picker button.
        let colour_btn = egui::Button::new(
            egui::RichText::new("■").color(egui::Color32::from_rgb(color.r, color.g, color.b)),
        )
        .min_size(egui::vec2(28.0, 24.0));
        let colour_resp = ui.add(colour_btn);
        if colour_resp.clicked() {
            app.layer_colour_picker = Some(layer.id);
            app.persist_settings();
        }

        // Linetype dropdown.
        egui::ComboBox::from_id_salt(format!("linetype_{}", layer.id))
            .selected_text(linetype_label)
            .show_ui(ui, |ui| {
                for lt in [
                    Linetype::Continuous,
                    Linetype::Dashed {
                        dash: 2.0,
                        gap: 2.0,
                    },
                    Linetype::Hidden {
                        dash: 1.0,
                        gap: 1.0,
                    },
                    Linetype::Center {
                        dash: 2.0,
                        gap: 2.0,
                    },
                ] {
                    if ui
                        .selectable_label(layer.linetype == lt, lt.label())
                        .clicked()
                    {
                        let _ = app.doc.apply(
                            Command::SetLayerProperty {
                                layer_id: layer.id,
                                property: LayerProperty::Linetype(lt),
                            },
                            now,
                        );
                        app.persist_settings();
                    }
                }
            });

        // Lineweight input.
        let mut weight = lineweight.clamp(0.0, 999.0);
        let weight_resp = ui.add(egui::DragValue::new(&mut weight).speed(0.05).suffix(" mm"));
        if weight_resp.changed() {
            weight = weight.clamp(0.0, 999.0);
            if weight != lineweight {
                let _ = app.doc.apply(
                    Command::SetLayerProperty {
                        layer_id: layer.id,
                        property: LayerProperty::Lineweight(weight),
                    },
                    now,
                );
                app.persist_settings();
            }
        }

        // Printable checkbox.
        ui.checkbox(&mut printable, "").on_hover_text(if printable {
            "Printable"
        } else {
            "Non-printable"
        });
        if printable != layer.printable {
            let _ = app.doc.apply(
                Command::SetLayerProperty {
                    layer_id: layer.id,
                    property: LayerProperty::Printable(printable),
                },
                now,
            );
            app.persist_settings();
        }
    });
}

/// Panel-scoped keyboard shortcuts for the layer table (T-227h). They act on
/// the selected row only, so with nothing selected every key passes through
/// untouched. `consume_key` keeps a key from reaching other handlers on the
/// same frame.
fn handle_layer_shortcuts(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    now: i64,
    layers: &[CoreLayer],
) {
    use crate::command_palette::{LayerGroupPickAction, LayerPickAction, PendingForm};

    let Some(row) = app.layer_selection else {
        return;
    };

    // Space: toggle the selected layer's visibility.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
        if let LayerRow::Layer(layer_id) = row {
            if let Some(layer) = layers.iter().find(|l| l.id == layer_id) {
                let visible = !layer.visible;
                let _ = app.doc.apply(
                    Command::SetLayerProperty {
                        layer_id,
                        property: LayerProperty::Visible(visible),
                    },
                    now,
                );
                app.persist_settings();
            }
        }
    }

    // K: toggle the selected layer's lock.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::K)) {
        if let LayerRow::Layer(layer_id) = row {
            if let Some(layer) = layers.iter().find(|l| l.id == layer_id) {
                let locked = !layer.locked;
                let _ = app.doc.apply(
                    Command::SetLayerProperty {
                        layer_id,
                        property: LayerProperty::Locked(locked),
                    },
                    now,
                );
                app.persist_settings();
            }
        }
    }

    // F2: rename the selected row in place.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F2)) {
        app.layer_edit_target = match row {
            LayerRow::Layer(layer_id) => Some(EditTarget::LayerName(layer_id)),
            LayerRow::Group(group_id) => Some(EditTarget::GroupName(group_id)),
        };
    }

    // Del: delete through the palette's picker form, whose confirmation
    // step (and the default layer's protection) stays intact.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)) {
        match row {
            LayerRow::Layer(layer_id) => {
                let index = app
                    .layer_labels()
                    .iter()
                    .position(|(id, _)| *id == layer_id);
                if let Some(index) = index {
                    app.palette.open_form(PendingForm::LayerPick {
                        action: LayerPickAction::Delete,
                        layer: index,
                        value: false,
                    });
                }
            }
            LayerRow::Group(group_id) => {
                let index = app
                    .doc
                    .project()
                    .active_level()
                    .map(|level| {
                        level
                            .layer_groups_in_order()
                            .iter()
                            .position(|g| g.id == group_id)
                    })
                    .unwrap_or_default();
                if let Some(index) = index {
                    app.palette.open_form(PendingForm::LayerGroupPick {
                        action: LayerGroupPickAction::Delete,
                        group: index,
                        reassign: true,
                        layer: app.first_assignable_layer_index(),
                    });
                }
            }
        }
    }

    // Shift+G: group the selected layer under a fresh group.
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::G)) {
        if let LayerRow::Layer(layer_id) = row {
            let level = app.doc.project().active_level().expect("level");
            let existing: Vec<String> = level.layer_groups.iter().map(|g| g.name.clone()).collect();
            let mut index = existing.len() + 1;
            let mut name = format!("Group {index}");
            while existing.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                index += 1;
                name = format!("Group {index}");
            }
            drop(level);
            let _ = app.doc.apply(
                Command::CreateLayerGroup {
                    name: name.clone(),
                    parent: None,
                },
                now,
            );
            let group_id = app
                .doc
                .project()
                .active_level()
                .and_then(|level| level.layer_group_by_name(&name))
                .map(|g| g.id);
            if let Some(group_id) = group_id {
                let _ = app.doc.apply(
                    Command::AssignLayerToGroup {
                        layer_id,
                        group_id: Some(group_id),
                    },
                    now,
                );
                app.layer_selection = Some(LayerRow::Group(group_id));
            }
            app.persist_settings();
        }
    }
}

/// Render the ungrouped layers section header.
fn render_ungrouped_header(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new("Ungrouped")
            .small()
            .color(egui::Color32::from_rgb(
                SPEC.component.text.muted.r(),
                SPEC.component.text.muted.g(),
                SPEC.component.text.muted.b(),
            )),
    );
}

/// Render the footer with an Add Layer button.
fn render_footer(ui: &mut egui::Ui, app: &mut crate::LintelApp) {
    ui.horizontal(|ui| {
        let btn = egui::Button::new("Add Layer").min_size(egui::vec2(80.0, 24.0));
        let resp = ui.add(btn);
        if resp.clicked() {
            let next_name = next_layer_name(app);
            let _ = app.doc.apply(
                Command::CreateLayer {
                    name: next_name,
                    color: None,
                    linetype: Linetype::Continuous,
                    lineweight_mm: 0.25,
                },
                now_epoch_s(),
            );
            app.persist_settings();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Click a name to select · Space/K/F2/Del/Shift+G act on it")
                    .small()
                    .color(egui::Color32::from_rgb(
                        SPEC.component.text.hint.r(),
                        SPEC.component.text.hint.g(),
                        SPEC.component.text.hint.b(),
                    )),
            );
        });
    });
}

/// Colour picker popup for a layer.
fn render_colour_picker(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    layer_id: LayerId,
    now: i64,
) {
    egui::Window::new("Layer colour")
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            let level = app.doc.project().active_level().expect("level");
            let layer = level.layer(layer_id).expect("layer");
            let default_rgb = Rgb::new(
                SPEC.component.text.primary.r(),
                SPEC.component.text.primary.g(),
                SPEC.component.text.primary.b(),
            );
            let current = layer.color.unwrap_or(default_rgb);
            let mut egui_color = [current.r, current.g, current.b];
            egui::color_picker::color_edit_button_srgb(ui, &mut egui_color);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    let new_rgb = Rgb::new(egui_color[0], egui_color[1], egui_color[2]);
                    let _ = app.doc.apply(
                        Command::SetLayerProperty {
                            layer_id,
                            property: LayerProperty::Color(Some(new_rgb)),
                        },
                        now,
                    );
                    app.layer_colour_picker = None;
                    app.persist_settings();
                }
                if ui.button("Cancel").clicked() {
                    app.layer_colour_picker = None;
                }
            });
        });
}

/// Compute the next unused layer name.
fn next_layer_name(app: &crate::LintelApp) -> String {
    let level = app.doc.project().active_level().expect("level");
    let existing: std::collections::HashSet<&str> =
        level.layers.iter().map(|l| l.name.as_str()).collect();
    for i in 1..=1000 {
        let name = format!("Layer {i}");
        if !existing.contains(name.as_str()) {
            return name;
        }
    }
    "Layer".to_string()
}

fn now_epoch_s() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
