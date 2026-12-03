//! Layers panel content (v0.22.1, T-227).
//!
//! Full hierarchical layer table: groups (collapsible) → layers, with
//! visibility, lock, name, colour, linetype, lineweight and printability.
//! Every colour comes from `crate::theme` tokens — no hardcoded colours
//! (guide II.30.6).

use crate::theme::SPEC;
use eframe::egui;
use lintel_core::{layer::Layer as CoreLayer, Command, LayerGroupId, LayerId, LayerProperty, Linetype, Rgb};
use lintel_core::level::Level;

/// Which UI element (if any) is being inline-edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditTarget {
    /// Editing a layer's name. `layer_id` is the layer.
    LayerName(LayerId),
    /// Editing a group's name. `group_id` is the group.
    GroupName(LayerGroupId),
}

pub fn layers_panel(ui: &mut egui::Ui, app: &mut crate::LintelApp, now: i64) {
    let Some(level) = app.doc.project().active_level() else {
        ui.label("No active level");
        return;
    };

    ui.vertical(|ui| {
        ui.heading("Layers");
        ui.separator();

        let layer_count = level.layers.len();
        if layer_count == 0 {
            render_empty_state(ui, app);
            return;
        }

        render_table_header(ui);
        ui.separator();

        // Build rendering order: groups first (respecting layer_group_order),
        // then ungrouped layers.
        let group_order = &level.layer_group_order;
        let groups_by_id: std::collections::HashMap<_, _> =
            level.layer_groups.iter().map(|g| (g.id, g)).collect();
        let ungrouped: Vec<&CoreLayer> = level.ungrouped_layers();

        // Render groups.
        for group_id in group_order {
            let Some(group) = groups_by_id.get(group_id) else {
                continue;
            };
            render_group_row(ui, app, level, group, now);
        }

        // Render ungrouped layers.
        if !ungrouped.is_empty() {
            render_ungrouped_header(ui);
            for layer in ungrouped {
                render_layer_row(ui, app, level, layer, now);
            }
        }

        ui.separator();
        render_footer(ui, app);
    });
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
        let btn = egui::Button::new("Create Layer")
            .min_size(egui::vec2(100.0, 28.0))
            .on_hover_text("Add the first drawing layer");
        if ui.add(btn).clicked() {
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
    level: &Level,
    group: &lintel_core::LayerGroup,
    now: i64,
) {
    let group_name = group.name.clone();

    egui::CollapsingHeader::new(&group_name)
        .default_open(!group.is_collapsed)
        .show(ui, |ui| {
            ui.indent("layers_group", |ui| {
                for layer_id in &group.layer_ids {
                    if let Some(layer) = level.layer(*layer_id) {
                        render_layer_row(ui, app, level, layer, now);
                    }
                }
            });
        });

    // Rename group inline when edit target matches.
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
    if resp.lost_focus() || resp.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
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
    } else if resp.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        app.layer_edit_target = None;
    }
    resp.request_focus();
}

/// Render a single layer row.
fn render_layer_row(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    level: &Level,
    layer: &CoreLayer,
    now: i64,
) {
    let is_default = layer.id == LayerId::DEFAULT;
    let mut visible = layer.visible;
    let mut locked = layer.locked;
    let mut printable = layer.printable;
    let color = layer.color.unwrap_or(SPEC.component.text.primary);
    let linetype_label = layer.linetype.label();
    let lineweight = layer.lineweight_mm;

    // Inline name editing.
    let editing_name = app.layer_edit_target == Some(EditTarget::LayerName(layer.id));

    ui.horizontal(|ui| {
        // Visibility toggle.
        let vis_btn = egui::Button::new(egui::RichText::new(if visible { "👁" } else { "🙈" }))
            .fill(egui::Color32::TRANSPARENT)
            .min_size(egui::vec2(24.0, 24.0));
        if ui.add(vis_btn).clicked() {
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
        if ui.add(lock_btn).clicked() {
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
        ui.label(if locked { "🔒" } else { "—" })
            .on_hover_text(if locked { "Locked" } else { "Unlocked" });

        // Name (editable or label).
        if editing_name {
            let mut name = layer.name.clone();
            let resp = ui.text_edit_singleline(&mut name);
            if resp.lost_focus() || resp.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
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
            } else if resp.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                app.layer_edit_target = None;
            }
            resp.request_focus();
        } else {
            let name_label = egui::RichText::new(&layer.name).color(if locked {
                SPEC.component.text.muted
            } else {
                SPEC.component.text.primary
            });
            let name_btn = egui::Button::new(name_label)
                .fill(egui::Color32::TRANSPARENT)
                .min_size(egui::vec2(0.0, 24.0));
            if ui.add(name_btn).double_clicked() {
                app.layer_edit_target = Some(EditTarget::LayerName(layer.id));
            } else if ui.add(name_btn).clicked() {
                // Select the layer.
            }
        }

        ui.separator();

        // Colour picker button.
        let colour_btn = egui::Button::new(egui::RichText::new("■").color(color))
            .min_size(egui::vec2(28.0, 24.0));
        if ui.add(colour_btn).clicked() {
            app.layer_colour_picker = Some(layer.id);
            app.persist_settings();
        }
        if let Some(picking_id) = app.layer_colour_picker {
            if picking_id == layer.id {
                render_colour_picker(ui, app, layer.id, now);
            }
        }

        // Linetype dropdown.
        egui::ComboBox::from_id_source(format!("linetype_{}", layer.id))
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
        let mut weight = lineweight;
        let weight_resp = ui.add(
            egui::DragValue::new(&mut weight)
                .speed(0.05)
                .clamp_range(0.0..=999.0)
                .suffix(" mm"),
        );
        if weight_resp.changed() && weight != lineweight {
            let _ = app.doc.apply(
                Command::SetLayerProperty {
                    layer_id: layer.id,
                    property: LayerProperty::Lineweight(weight),
                },
                now,
            );
            app.persist_settings();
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

        // Inline actions for default-layer restrictions.
        if is_default {
            ui.label("default layer");
        }
    });
}

/// Render the ungrouped layers section header.
fn render_ungrouped_header(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new("Ungrouped")
            .small()
            .color(SPEC.component.text.muted),
    );
}

/// Render the footer with an Add Layer button.
fn render_footer(ui: &mut egui::Ui, app: &mut crate::LintelApp) {
    ui.horizontal(|ui| {
        let btn = egui::Button::new("Add Layer").min_size(egui::vec2(80.0, 24.0));
        if ui.add(btn).clicked() {
            let next_name = next_layer_name(app);
            let _ = app
                .doc
                .apply(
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
                egui::RichText::new("Double-click a name to rename")
                    .small()
                    .color(SPEC.component.text.hint),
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
            let current = layer.color.unwrap_or(SPEC.component.text.primary);
            let mut egui_color = egui::Color32::from_rgb(current.r, current.g, current.b);
            egui::color_picker::color_edit_button_srgb(ui, &mut egui_color);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    let new_rgb = Rgb::new(egui_color.r(), egui_color.g(), egui_color.b());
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
