use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Language {
    English,
    Vietnamese,
}

impl Default for Language {
    fn default() -> Self {
        Language::English
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PasswordEntry {
    pub id: String,
    pub value: String,
    pub created_at: String,
    pub label: String,
    pub length: usize,
    pub strength: u8,
    pub category: String,
    pub tags: Vec<String>,
    pub is_favorite: bool,
    pub usage_count: u32,
    pub last_used: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub auto_copy: bool,
    pub auto_clear: bool,
    pub clear_after_seconds: u64,
    pub show_strength_bar: bool,
    pub compact_mode: bool,
    pub default_length: usize,
    pub password_options: PasswordOptions,
    pub theme: Theme,
    pub export_format: ExportFormat,
    pub language: Language,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Theme {
    Dark,
    Light,
    Auto,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum ExportFormat {
    Json,
    Csv,
    Txt,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_copy: true,
            auto_clear: false,
            clear_after_seconds: 30,
            show_strength_bar: true,
            compact_mode: false,
            default_length: 16,
            password_options: PasswordOptions::default(),
            theme: Theme::Dark,
            export_format: ExportFormat::Json,
            language: Language::English,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PasswordOptions {
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_numbers: bool,
    pub include_symbols: bool,
    pub exclude_ambiguous: bool,
    pub exclude_similar: bool,
    pub custom_charset: String,
    pub use_custom_charset: bool,
    pub min_uppercase: usize,
    pub min_lowercase: usize,
    pub min_numbers: usize,
    pub min_symbols: usize,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            include_uppercase: true,
            include_lowercase: true,
            include_numbers: true,
            include_symbols: true,
            exclude_ambiguous: true,
            exclude_similar: false,
            custom_charset: String::new(),
            use_custom_charset: false,
            min_uppercase: 1,
            min_lowercase: 1,
            min_numbers: 1,
            min_symbols: 1,
        }
    }
}

#[derive(PartialEq)]
pub enum PasswordType {
    Random,
    Passphrase,
    Pattern,
    Memorable,
}

#[derive(PartialEq)]
pub enum ViewMode {
    Generate,
    History,
    Analytics,
    Settings,
}
