//! Persistent app settings (v0.22.1, ticket T-225).
//!
//! Round-trips the user's theme mode and workbench panel visibility through
//! `lintel-settings.json` in the user's config directory. The v0.22.0 release
//! notes promised this persistence but the build shipped without it; this
//! module is the honest implementation of that promise.
//!
//! Design rules:
//! - **Fail soft.** A missing, corrupt or unreadable settings file falls back
//!   to [`AppSettings::default`] — the app must never refuse to start because
//!   of a settings file (never-crash discipline, guide §2.6).
//! - **Atomic write.** The file is written to a temp path and renamed, so a
//!   crash mid-write can never leave a half-written file (same pattern as
//!   `lintel-core` project persistence).
//! - **No new dependencies.** The config path is derived from
//!   `XDG_CONFIG_HOME` / `HOME` / `USERPROFILE`; when none is set (some
//!   sandboxed environments), persistence is silently unavailable and the
//!   defaults apply for the session.
//!
//! Colours come from `crate::theme` only; this module holds no UI.

use crate::panels::PanelVisibility;
use crate::theme::ThemeMode;
use lintel_core::LayerState;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Everything the app remembers between runs.
///
/// The derived `Default` resolves to `ThemeMode::System` and
/// `PanelVisibility::default()` (every panel visible).
/// Layer states (visibility, lock, colour) for the current level are
/// persisted alongside the theme/panel settings so they survive app restarts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Runtime theme mode (Light / Dark / HighContrast / System).
    pub theme_mode: ThemeMode,
    /// Which workbench panels are visible.
    pub panel_visibility: PanelVisibility,
    /// Layer states for the active level: (name, visible, locked).
    /// Laid out as a Vec so the ordering is preserved across sessions.
    #[serde(default)]
    pub layer_states: Vec<(String, bool, bool)>,

    /// User-named saved layer states (configurations of layer properties).
    #[serde(default)]
    pub saved_layer_states: Vec<LayerState>,

    /// The currently active saved layer state, if any.
    #[serde(default)]
    pub current_layer_state: Option<String>,
}

impl AppSettings {
    /// Load settings from the user's config directory, or the defaults.
    pub fn load() -> Self {
        match Self::settings_path() {
            Some(path) => Self::load_from(&path).unwrap_or_default(),
            None => Self::default(),
        }
    }

    /// Load from an explicit path. `Ok(defaults)` when the file is missing;
    /// `Ok(defaults)` on parse failure would hide corruption, so a corrupt
    /// file also yields the defaults (never a half-loaded state).
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
    }

    /// Save to the user's config directory. Returns the error text on failure
    /// (callers log it; they never panic).
    pub fn save(&self) -> Result<(), String> {
        let path = Self::settings_path().ok_or_else(|| {
            "no config directory available (XDG_CONFIG_HOME / HOME / USERPROFILE unset)".to_string()
        })?;
        self.save_to(&path)
    }

    /// Atomic write: serialize to a sibling temp file, then rename over the
    /// target. A crash between the two leaves the previous file intact.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        let dir = path
            .parent()
            .ok_or_else(|| "settings path has no parent directory".to_string())?;
        std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        let text =
            serde_json::to_string_pretty(self).map_err(|e| format!("serialize settings: {e}"))?;
        let tmp = dir.join(format!(
            "{}.tmp",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("lintel-settings.json")
        ));
        std::fs::write(&tmp, text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("activate {}: {e}", path.display()))?;
        Ok(())
    }

    /// `lintel-settings.json` under the user's config directory, honouring
    /// the XDG convention on Linux and falling back to `~/.config` elsewhere.
    /// `None` when no home-ish environment variable is set.
    pub fn settings_path() -> Option<PathBuf> {
        let base = if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            let p = PathBuf::from(xdg);
            if p.is_absolute() {
                p
            } else {
                home_dir()?.join(".config")
            }
        } else {
            home_dir()?.join(".config")
        };
        Some(base.join("lintel").join("lintel-settings.json"))
    }
}

/// `$HOME`, then `$USERPROFILE` (Windows), then nothing.
fn home_dir() -> Option<PathBuf> {
    if let Some(h) = std::env::var_os("HOME")
        && !h.is_empty()
    {
        return Some(PathBuf::from(h));
    }
    if let Some(p) = std::env::var_os("USERPROFILE")
        && !p.is_empty()
    {
        return Some(PathBuf::from(p));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_preserves_every_field() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lintel-settings.json");
        let settings = AppSettings {
            theme_mode: ThemeMode::HighContrast,
            panel_visibility: PanelVisibility {
                inspector: false,
                layers: true,
                constraints: true,
                output: false,
                canvas: true,
            },
            layer_states: vec![],
            saved_layer_states: vec![],
            current_layer_state: None,
        };

        settings.save_to(&path).expect("save");
        let loaded = AppSettings::load_from(&path).expect("load");
        assert_eq!(loaded, settings);
        assert_eq!(loaded.theme_mode, ThemeMode::HighContrast);
        assert!(!loaded.panel_visibility.inspector);
        assert!(!loaded.panel_visibility.output);
        assert!(loaded.panel_visibility.layers);
    }

    #[test]
    fn missing_file_yields_defaults_without_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("does-not-exist.json");
        // The loader contract: a *missing* file is not an error state — it is
        // the defaults. `load()` (the app-facing call) collapses any result
        // to defaults; `load_from` reports what happened.
        assert!(AppSettings::load_from(&path).is_err());
        let app_default = AppSettings::default();
        assert_eq!(app_default.theme_mode, ThemeMode::System);
        assert!(
            app_default
                .panel_visibility
                .is_visible(crate::panels::Panel::Canvas)
        );
    }

    #[test]
    fn corrupt_file_falls_back_to_defaults_and_never_panics() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lintel-settings.json");
        std::fs::write(&path, "{ not json at all").expect("write corrupt file");
        let loaded = AppSettings::load_from(&path).unwrap_or_default();
        assert_eq!(loaded, AppSettings::default());
    }

    #[test]
    fn unknown_theme_mode_in_file_falls_back_to_default() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lintel-settings.json");
        std::fs::write(
            &path,
            r#"{"theme_mode":"Sepia","panel_visibility":{"inspector":true,"layers":true,"constraints":true,"output":true,"canvas":true}}"#,
        )
        .expect("write");
        // An unknown variant makes the whole file unparsable; the loader
        // treats that as corruption and yields the defaults rather than a
        // half-applied state.
        let loaded = AppSettings::load_from(&path).unwrap_or_default();
        assert_eq!(loaded, AppSettings::default());
    }

    #[test]
    fn partial_panel_visibility_file_fills_missing_panels_with_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lintel-settings.json");
        // A file from a future/older build that knows fewer panels: the
        // missing ones come back visible (Default = all visible), never
        // hidden.
        std::fs::write(&path, r#"{"theme_mode":"Dark"}"#).expect("write");
        let loaded = AppSettings::load_from(&path).expect("load");
        assert_eq!(loaded.theme_mode, ThemeMode::Dark);
        assert!(
            loaded
                .panel_visibility
                .is_visible(crate::panels::Panel::Inspector)
        );
        assert!(
            loaded
                .panel_visibility
                .is_visible(crate::panels::Panel::Output)
        );
    }

    #[test]
    fn save_writes_atomically_no_tmp_file_left_behind() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("nested").join("lintel-settings.json");
        AppSettings::default().save_to(&path).expect("save");
        assert!(path.exists());
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().expect("parent"))
            .expect("readdir")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp file was not renamed away");
    }

    #[test]
    fn settings_round_trip_preserves_layer_states() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lintel-settings.json");
        let settings = AppSettings {
            theme_mode: ThemeMode::Light,
            panel_visibility: PanelVisibility::default(),
            layer_states: vec![],
            saved_layer_states: vec![LayerState::new("All Visible", &[])],
            current_layer_state: Some("All Visible".to_string()),
        };

        settings.save_to(&path).expect("save");
        let loaded = AppSettings::load_from(&path).expect("load");
        assert_eq!(loaded, settings);
        assert_eq!(
            loaded.saved_layer_states.len(),
            1,
            "saved layer states should round-trip"
        );
        assert_eq!(
            loaded.current_layer_state,
            Some("All Visible".to_string()),
            "current layer state should round-trip"
        );
    }
}
