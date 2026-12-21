// PodBox — Storage / Configuration Utilities
// Handles reading/writing app settings and user preferences

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

/// Application-wide settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Auto-connect on startup
    pub auto_connect: bool,
    /// Default sync destination path
    pub default_sync_path: String,
    /// Theme preference (dark/light)
    pub theme: ThemeMode,
    /// Language code
    pub language: String,
    /// Whether to show notifications
    pub notifications_enabled: bool,
    /// Last used shop API token
    pub api_token: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_connect: true,
            default_sync_path: String::new(),
            theme: ThemeMode::Dark,
            language: "en".to_string(),
            notifications_enabled: true,
            api_token: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

/// Thread-safe settings state
static SETTINGS: Mutex<Option<AppSettings>> = Mutex::new(None);

/// Load settings from disk
pub fn load_settings() -> AppSettings {
    // Try loading from app directory
    if let Some(app_dir) = dirs_next::config_dir() {
        let settings_path = app_dir.join("podbox").join("settings.json");
        if settings_path.exists() {
            if let Ok(data) = std::fs::read_to_string(&settings_path) {
                if let Ok(settings) = serde_json::from_str(&data) {
                    return settings;
                }
            }
        }
    }
    
    AppSettings::default()
}

/// Save settings to disk
pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    if let Some(app_dir) = dirs_next::config_dir() {
        let podbox_dir = app_dir.join("podbox");
        std::fs::create_dir_all(&podbox_dir).map_err(|e| e.to_string())?;
        
        let settings_path = podbox_dir.join("settings.json");
        let data = serde_json::to_string_pretty(settings)
            .map_err(|e| e.to_string())?;
        
        std::fs::write(&settings_path, data)
            .map_err(|e| format!("Cannot write settings: {}", e))?;
        
        *SETTINGS.lock().unwrap() = Some(settings.clone());
        Ok(())
    } else {
        Err("Cannot determine config directory".to_string())
    }
}

/// Get current settings in memory
pub fn get_current_settings() -> Option<AppSettings> {
    SETTINGS.lock().unwrap().clone()
}

/// Initialize settings on startup
pub fn init_settings() -> AppSettings {
    let settings = load_settings();
    *SETTINGS.lock().unwrap() = Some(settings.clone());
    settings
}
