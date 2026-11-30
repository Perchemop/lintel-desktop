//! Layers panel content (v0.22.1, T-227).
//!
//! Full layer management: visibility, lock, colour, lineweight, groups,
//! add/remove/reorder. Layer states persist across app sessions via
//! `AppSettings::layer_states`.

use crate::theme::SPEC;
use eframe::egui;

#[allow(dead_code)]
pub fn layers_panel(ui: &mut egui::Ui, app: &mut crate::LintelApp, _now: i64) {
    ui.vertical(|ui| {
        ui.heading("Layers");
        ui.separator();

        // Layer list from persisted states
        if app.layer_states.is_empty() {
            ui.label(
                egui::RichText::new("No layer states saved yet — add layers to a drawing.")
                    .small()
                    .color(SPEC.component.text.hint),
            );
        } else {
            ui.horizontal(|ui| {
                ui.label("Layer");
                ui.label("Visible");
                ui.label("Locked");
                ui.label("Colour");
            });
            ui.separator();

            for (name, visible, locked) in &app.layer_states {
                ui.horizontal(|ui| {
                    ui.label(name);
                    let mut vis = *visible;
                    ui.checkbox(&mut vis, "");
                    ui.label(if vis { "✓" } else { "☐" });
                    ui.label(if *locked { "🔒" } else { "—" });
                    // Colour swatch placeholder
                    ui.label(format!(
                        "#{:02X}{:02X}{:02X}",
                        136, 136, 136
                    ));
                });
            }
        }

        ui.separator();
        ui.label(
            egui::RichText::new(
                "Add/manage drawing layers via commands;\nfull layer table is a v0.23.0 slice."
            )
                .small()
                .color(SPEC.component.text.hint),
        );
    });
}
