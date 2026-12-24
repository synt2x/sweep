use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeySettings {
    pub enabled: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            ctrl: true,
            alt: false,
            shift: false,
            key: "J".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub auto_start: bool,
    pub auto_clean_enabled: bool,
    pub auto_clean_minutes: u32,
    pub hotkey: HotkeySettings,
    pub minimize_to_tray: bool,
    pub close_to_tray: bool,
    pub start_minimized: bool,
    pub selected_categories: Option<Vec<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_start: false,
            auto_clean_enabled: false,
            auto_clean_minutes: 30,
            hotkey: HotkeySettings::default(),
            minimize_to_tray: true,
            close_to_tray: true,
            start_minimized: false,
            selected_categories: None,
        }
    }
}

fn settings_dir() -> Option<PathBuf> {
    BaseDirs::new().map(|b| b.data_local_dir().join("Sweep"))
}

fn settings_path() -> Option<PathBuf> {
    settings_dir().map(|d| d.join("settings.json"))
}

pub fn load() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };
    let Ok(bytes) = fs::read(&path) else {
        return Settings::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

pub fn save(settings: &Settings) -> Result<(), String> {
    let Some(dir) = settings_dir() else {
        return Err("Could not resolve settings directory".to_string());
    };
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create settings dir: {e}"))?;
    let path = dir.join("settings.json");
    let data = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| format!("Failed to save settings: {e}"))
}
