use std::fs;
use std::path::PathBuf;
use once_cell::sync::Lazy;
use crate::models::{PasswordEntry, AppSettings};

static HISTORY_PATH: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| ".".into());
    path.push("superpass_history.json");
    path
});

static SETTINGS_PATH: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| ".".into());
    path.push("superpass_settings.json");
    path
});

pub fn load_history() -> Vec<PasswordEntry> {
    match fs::read_to_string(&*HISTORY_PATH) {
        Ok(data) => {
            match serde_json::from_str(&data) {
                Ok(entries) => entries,
                Err(e) => {
                    eprintln!("Error parsing history file: {}", e);
                    Vec::new()
                }
            }
        }
        Err(_) => Vec::new()
    }
}

pub fn save_history(entries: &[PasswordEntry]) {
    if let Some(parent) = HISTORY_PATH.parent() {
        let _ = fs::create_dir_all(parent);
    }
    
    match serde_json::to_string_pretty(entries) {
        Ok(data) => {
            if let Err(e) = fs::write(&*HISTORY_PATH, data.as_bytes()) {
                eprintln!("Error saving history: {}", e);
            }
        }
        Err(e) => {
            eprintln!("Error serializing history: {}", e);
        }
    }
}

pub fn load_settings() -> AppSettings {
    match fs::read_to_string(&*SETTINGS_PATH) {
        Ok(data) => {
            match serde_json::from_str(&data) {
                Ok(settings) => settings,
                Err(e) => {
                    eprintln!("Error parsing settings file: {}", e);
                    AppSettings::default()
                }
            }
        }
        Err(_) => AppSettings::default()
    }
}

pub fn save_settings(settings: &AppSettings) {
    if let Some(parent) = SETTINGS_PATH.parent() {
        let _ = fs::create_dir_all(parent);
    }
    
    match serde_json::to_string_pretty(settings) {
        Ok(data) => {
            if let Err(e) = fs::write(&*SETTINGS_PATH, data.as_bytes()) {
                eprintln!("Error saving settings: {}", e);
            }
        }
        Err(e) => {
            eprintln!("Error serializing settings: {}", e);
        }
    }
} 