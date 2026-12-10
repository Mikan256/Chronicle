use std::fs;
use std::path::{Path, PathBuf};

use crate::model::project::GlobalSettings;

/// Reads settings from `path`, falling back to defaults when the file is
/// missing or unreadable.
pub fn load_global_settings_from(path: &Path) -> GlobalSettings {
    if !path.exists() {
        return GlobalSettings::default();
    }
    fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|json| serde_json::from_str(&json).map_err(|e| e.to_string()))
        .unwrap_or_else(|_| GlobalSettings::default())
}

/// Writes settings to `path`, creating its parent directory if needed.
pub fn save_global_settings_to(path: &Path, settings: &GlobalSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

/// The home-directory settings path used by the pre-`data_dir` builds.
///
/// Kept for callers that still want a per-user file; application state uses
/// `data_dir()/settings.json` instead so tests never touch the real home.
pub fn legacy_settings_path() -> PathBuf {
    let config_dir = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join(".config")
        });
    config_dir.join("chronicle").join("settings.json")
}

pub fn save_global_settings(settings: &GlobalSettings) -> Result<(), String> {
    save_global_settings_to(&legacy_settings_path(), settings)
}

pub fn save_last_project_path(path: Option<&str>) {
    let mut settings = load_global_settings();
    settings.last_project_path = path.map(|s| s.to_string());
    let _ = save_global_settings(&settings);
}

pub fn load_global_settings() -> GlobalSettings {
    load_global_settings_from(&legacy_settings_path())
}
