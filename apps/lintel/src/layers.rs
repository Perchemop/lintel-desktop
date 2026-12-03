//! Layers panel content (v0.22.1, T-227).
//!
//! Full hierarchical layer table: groups (collapsible) → layers, with
//! visibility, lock, name, colour, linetype, lineweight and printability.
//! Every colour comes from `crate::theme` tokens — no hardcoded colours
//! (guide II.30.6).

use crate::theme::SPEC;
use eframe::egui;
use lintel_core::{Command, LayerGroupId, LayerId, LayerProperty, Linetype, Rgb};

/// Which UI element (if any) is being inline-edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditTarget {
    /// Editing a layer's name. `layer_id` is the layer.
    LayerName(LayerId),
    /// Editing a group's name. `group_id` is the group.
    GroupName(LayerGroupId),
}

#[allow(clippy::too_many_arguments)]
pub fn layers_panel(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    now: i64,
) {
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
        let groups_by_id: std::collections::HashMap<_, _> = level
            .layer_groups
            .iter()
            .map(|g| (g.id, g))
            .collect();
        let ungrouped: Vec<&lintel_core::Layer> = level.ungrouped_layers();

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
                .color(SPEC.component.muted_text),
        );
        ui.add_space(8.0);
        if ui
            .button("Create Layer")
            .min_size(egui::vec2(100.0, 28.0))
            .on_hover_text("Add the first drawing layer")
            .clicked()
        {
            let _ = app.doc.apply(
                Command::CreateLayer {
                    name: "Layer 1".to_string(),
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
    level: &lintel_core::Level,
    group: &lintel_core::LayerGroup,
    now: i64,
) {
    let group_name = group.name.clone();

    egui::CollapsingHeader::new(&group_name)
        .id_source(group.id)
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

    // Context menu on the group header area.
    ui.context_menu(|ui| {
        render_group_context_menu(ui, app, group.id, &group_name, now);
    });
}

/// Render a single layer row.
fn render_layer_row(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    level: &lintel_core::Level,
    layer: &lintel_core::Layer,
    now: i64,
) {
    let is_default = layer.id == LayerId::DEFAULT;
    let mut visible = layer.visible;
    let mut locked = layer.locked;
    let mut printable = layer.printable;
    let color = layer.color.unwrap_or(SPEC.component.body_text);
    let linetype_label = layer.linetype.label();
    let lineweight = layer.lineweight_mm;

    // Inline name editing.
    let editing_name = matches!(
        app.layer_edit_target,
        Some(EditTarget::LayerName(layer.id))
    );

    ui.horizontal(|ui| {
        // Visibility (eye icon).
        let vis_icon = if visible { "👁" } else { "🙈" };
        let vis_btn = egui::Button::new(egui::RichText::new(vis_icon))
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
        ui.label(if visible { "✓" } else { "✗" }).on_hover_text(
            if visible {
                "Visible"
            } else {
                "Hidden"
            },
        );

        // Lock.
        let lock_icon = if locked { "🔒" } else { "🔓" };
        let lock_btn = egui::Button::new(egui::RichText::new(lock_icon))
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
        ui.label(if locked { "🔒" } else { "—" }).on_hover_text(
            if locked {
                "Locked"
            } else {
                "Unlocked"
            },
        );

        // Name (editable or label).
        if editing_name {
            let mut name = layer.name.clone();
            let resp = ui.text_edit_singleline(&mut name);
            if resp.lost_focus() || resp.input(|i| i.key_pressed(egui::Key::Enter)) {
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
            } else if resp.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.layer_edit_target = None;
            }
            resp.request_focus();
        } else {
            let name_label = egui::RichText::new(&layer.name)
                .color(if locked {
                    SPEC.component.text.disabled
                } else {
                    SPEC.component.body_text
                });
            let name_btn = egui::Button::new(name_label)
                .fill(egui::Color32::TRANSPARENT)
                .min_size(egui::vec2(0.0, 24.0));
            if ui.add(name_btn).double_clicked() {
                app.layer_edit_target =
                    Some(EditTarget::LayerName(layer.id));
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
                    if ui.selectable_label(layer.linetype == lt, lt.label()).clicked()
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
        ui.checkbox(&mut printable, "")
            .on_hover_text(if printable { "Printable" } else { "Non-printable" });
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

        // Context menu on right-click of the row.
        ui.context_menu(|ui| {
            render_layer_context_menu(ui, app, layer, now);
        });
    });
}

/// Layer context menu (right-click on a layer row).
fn render_layer_context_menu(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    layer: &lintel_core::Layer,
    now: i64,
) {
    let is_default = layer.id == LayerId::DEFAULT;

    if ui.button("Rename layer (F2)").clicked() {
        app.layer_edit_target = Some(EditTarget::LayerName(layer.id));
        ui.close_menu();
    }
    ui.separator();

    if ui.button("Save layer state").clicked() {
        let default_name = format!("State for {}", layer.name);
        let _ = app.doc.apply(
            Command::SaveLayerState { name: default_name },
            now,
        );
        app.persist_settings();
        ui.close_menu();
    }
    if ui.button("Restore layer state").clicked() {
        let level = app.doc.project().active_level().expect("level");
        let states: Vec<String> = level
            .layer_states
            .iter()
            .map(|s| s.name.clone())
            .collect();
        if states.is_empty() {
            ui.label("No saved states");
        } else {
            for name in states {
                if ui.button(&name).clicked() {
                    let _ = app.doc.apply(
                        Command::RestoreLayerState { name },
                        now,
                    );
                    app.persist_settings();
                    ui.close_menu();
                }
            }
        }
    }
    ui.separator();

    if !is_default {
        if ui.button("Create group from selection").clicked() {
            let _ = app.doc.apply(
                Command::CreateLayerGroup {
                    name: format!("Group for {}", layer.name),
                    parent: None,
                },
                now,
            );
            app.persist_settings();
            ui.close_menu();
        }
        if ui.button("Assign to group").clicked() {
            let level = app.doc.project().active_level().expect("level");
            if level.layer_groups.is_empty() {
                ui.label("No groups");
            } else {
                for group in &level.layer_groups {
                    if ui.button(&group.name).clicked() {
                        let _ = app.doc.apply(
                            Command::AssignLayerToGroup {
                                layer_id: layer.id,
                                group_id: Some(group.id),
                            },
                            now,
                        );
                        app.persist_settings();
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Ungroup").clicked() {
                    let _ = app.doc.apply(
                        Command::AssignLayerToGroup {
                            layer_id: layer.id,
                            group_id: None,
                        },
                        now,
                    );
                    app.persist_settings();
                    ui.close_menu();
                }
            }
        }
        if ui.button("Delete layer (Del)").clicked() {
            let _ = app.doc.apply(
                Command::DeleteLayer { layer_id: layer.id },
                now,
            );
            app.persist_settings();
            ui.close_menu();
        }
    } else {
        ui.label("Default layer cannot be deleted or grouped");
    }
}

/// Render the ungrouped layers section header.
fn render_ungrouped_header(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new("Ungrouped")
            .small()
            .color(SPEC.component.muted_text),
    );
}

/// Render the footer with an Add Layer button.
fn render_footer(ui: &mut egui::Ui, app: &mut crate::LintelApp) {
    ui.horizontal(|ui| {
        if ui.button("Add Layer").clicked() {
            let next_name = next_layer_name(app);
            let _ = app.doc.apply(
                Command::CreateLayer {
                    name: next_name,
                },
                now_epoch_s(),
            );
            app.persist_settings();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Right-click a layer or group for more options")
                    .small()
                    .color(SPEC.component.hint_text),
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
            let mut color = layer.color.unwrap_or(SPEC.component.body_text);
            egui::color_picker::color_edit_button_rgba(ui, &mut color);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    let _ = app.doc.apply(
                        Command::SetLayerProperty {
                            layer_id,
                            property: LayerProperty::Color(Rgb::new(
                                color.r(),
                                color.g(),
                                color.b(),
                            )),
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

/// Group context menu (right-click on group header).
fn render_group_context_menu(
    ui: &mut egui::Ui,
    app: &mut crate::LintelApp,
    group_id: LayerGroupId,
    group_name: &str,
    now: i64,
) {
    if ui.button("Rename group").clicked() {
        app.layer_edit_target = Some(EditTarget::GroupName(group_id));
        ui.close_menu();
    }
    ui.separator();
    if ui.button("Delete group").clicked() {
        let _ = app.doc.apply(
            Command::DeleteLayerGroup {
                group_id,
                reassign_children: true,
            },
            now,
        );
        app.persist_settings();
        ui.close_menu();
    }
}

/// Compute the next unused layer name.
fn next_layer_name(app: &crate::LintelApp) -> String {
    let level = app.doc.project().active_level().expect("level");
    let existing: std::collections::HashSet<&str> = level
        .layers
        .iter()
        .map(|l| l.name.as_str())
        .collect();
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
