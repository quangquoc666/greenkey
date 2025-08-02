use arboard::Clipboard;
use chrono::Local;
use eframe::egui::{Color32, Ui};
use rand::Rng;
use std::time::{Duration, Instant};

use crate::{
    generators::*,
    localization::Localization,
    models::{AppSettings, PasswordEntry, PasswordType},
    storage::save_history,
    utils::{calculate_strength_score, strength_to_text},
};

pub struct GenerateView {
    pub result: String,
    pub length: usize,
    pub label: String,
    pub keyword: String,
    pub password_type: PasswordType,
    pub passphrase_word_count: usize,
    pub passphrase_separator: String,
    pub passphrase_capitalize: bool,
    pub pattern_template: String,
    pub show_password: bool,
    pub copy_feedback: Option<Instant>,
    pub generation_time: Option<Instant>,
    pub clear_timer: Option<Instant>,
}

impl Default for GenerateView {
    fn default() -> Self {
        Self {
            result: String::new(),
            length: 16,
            label: String::new(),
            keyword: String::new(),
            password_type: PasswordType::Random,
            passphrase_word_count: 4,
            passphrase_separator: "-".to_string(),
            passphrase_capitalize: true,
            pattern_template: "Lllll-dddd".to_string(),
            show_password: true,
            copy_feedback: None,
            generation_time: None,
            clear_timer: None,
        }
    }
}

impl GenerateView {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        localization: &Localization,
        settings: &mut AppSettings,
        history: &mut Vec<PasswordEntry>,
        clipboard: &mut Result<Clipboard, arboard::Error>,
    ) {
        ui.spacing_mut().item_spacing.y = 8.0;

        // Password type selector
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.password_type,
                PasswordType::Random,
                &localization.get("random"),
            );
            ui.selectable_value(
                &mut self.password_type,
                PasswordType::Passphrase,
                &localization.get("passphrase"),
            );
            ui.selectable_value(
                &mut self.password_type,
                PasswordType::Pattern,
                &localization.get("pattern"),
            );
            ui.selectable_value(
                &mut self.password_type,
                PasswordType::Memorable,
                &localization.get("memorable"),
            );
        });

        ui.separator();

        // Input fields
        match self.password_type {
            PasswordType::Random => {
                ui.horizontal(|ui| {
                    ui.label(&localization.get("label"));
                    ui.text_edit_singleline(&mut self.label);
                });

                ui.horizontal(|ui| {
                    ui.label(&localization.get("keyword"));
                    ui.text_edit_singleline(&mut self.keyword);
                });

                ui.add(
                    eframe::egui::Slider::new(&mut self.length, 4..=128)
                        .text(&localization.get("length")),
                );
            }
            PasswordType::Passphrase => {
                ui.horizontal(|ui| {
                    ui.label(&localization.get("label"));
                    ui.text_edit_singleline(&mut self.label);
                });

                ui.add(
                    eframe::egui::Slider::new(&mut self.passphrase_word_count, 2..=10)
                        .text(&localization.get("words")),
                );

                ui.horizontal(|ui| {
                    ui.label(&localization.get("separator"));
                    ui.text_edit_singleline(&mut self.passphrase_separator);
                    ui.checkbox(
                        &mut self.passphrase_capitalize,
                        &localization.get("capitalize"),
                    );
                });
            }
            PasswordType::Pattern => {
                ui.horizontal(|ui| {
                    ui.label(&localization.get("label"));
                    ui.text_edit_singleline(&mut self.label);
                });

                ui.horizontal(|ui| {
                    ui.label(&localization.get("pattern_input"));
                    ui.text_edit_singleline(&mut self.pattern_template);
                });

                ui.small(&localization.get("pattern_help"));
            }
            PasswordType::Memorable => {
                ui.horizontal(|ui| {
                    ui.label(&localization.get("label"));
                    ui.text_edit_singleline(&mut self.label);
                });

                ui.add(
                    eframe::egui::Slider::new(&mut self.length, 6..=32)
                        .text(&localization.get("length")),
                );
            }
        }

        ui.separator();

        // Generate button
        let button_text = match self.password_type {
            PasswordType::Random => localization.get("generate_password"),
            PasswordType::Passphrase => localization.get("generate_passphrase"),
            PasswordType::Pattern => localization.get("generate_pattern"),
            PasswordType::Memorable => localization.get("generate_memorable"),
        };

        if ui
            .add_sized(
                [ui.available_width(), 40.0],
                eframe::egui::Button::new(&button_text),
            )
            .clicked()
        {
            self.generate_password(settings, history, clipboard);
        }

        if let Some(gen_time) = self.generation_time {
            if gen_time.elapsed() < Duration::from_secs(3) {
                ui.small(&localization.get("generated_instantly"));
            }
        }

        ui.separator();

        if !self.result.is_empty() {
            self.show_password_result(ui, localization, clipboard);
        }
    }

    fn show_password_result(
        &mut self,
        ui: &mut Ui,
        localization: &Localization,
        clipboard: &mut Result<Clipboard, arboard::Error>,
    ) {
        ui.horizontal(|ui| {
            ui.label(&localization.get("result"));

            if ui
                .button("👁")
                .on_hover_text(&localization.get("toggle_visibility"))
                .clicked()
            {
                self.show_password = !self.show_password;
            }

            if ui
                .button("📋")
                .on_hover_text(&localization.get("copy"))
                .clicked()
            {
                if let Ok(clipboard) = clipboard {
                    if clipboard.set_text(self.result.clone()).is_ok() {
                        self.copy_feedback = Some(Instant::now());
                    }
                }
            }
        });

        let mut display_text = if self.show_password {
            self.result.clone()
        } else {
            "●".repeat(self.result.chars().count())
        };

        ui.add_sized(
            [ui.available_width(), 32.0],
            eframe::egui::TextEdit::singleline(&mut display_text),
        );

        let strength = calculate_strength_score(&self.result);
        let (text, color) = strength_to_text(strength, localization);

        ui.horizontal(|ui| {
            ui.label(&localization.get("strength"));
            ui.colored_label(color, &text);

            let bar_rect = ui.allocate_space(eframe::egui::vec2(100.0, 8.0)).1;
            ui.painter().rect_filled(bar_rect, 2.0, Color32::GRAY);

            let fill_width = (bar_rect.width() * strength as f32 / 100.0).max(0.0);
            let fill_rect = eframe::egui::Rect::from_min_size(
                bar_rect.min,
                eframe::egui::vec2(fill_width, bar_rect.height()),
            );
            ui.painter().rect_filled(fill_rect, 2.0, color);
        });

        if let Some(feedback_time) = self.copy_feedback {
            if feedback_time.elapsed() < Duration::from_secs(2) {
                ui.colored_label(Color32::GREEN, &localization.get("copied"));
            } else {
                self.copy_feedback = None;
            }
        }
    }

    fn generate_password(
        &mut self,
        settings: &mut AppSettings,
        history: &mut Vec<PasswordEntry>,
        clipboard: &mut Result<Clipboard, arboard::Error>,
    ) {
        let start_time = Instant::now();

        self.result = match self.password_type {
            PasswordType::Random => {
                gen_password(self.length, &self.keyword, &settings.password_options)
            }
            PasswordType::Passphrase => generate_passphrase(
                self.passphrase_word_count,
                &self.passphrase_separator,
                self.passphrase_capitalize,
            ),
            PasswordType::Pattern => generate_pattern_password(&self.pattern_template),
            PasswordType::Memorable => generate_memorable_password(self.length),
        };

        let entry = PasswordEntry {
            id: format!(
                "{}{}",
                Local::now().timestamp(),
                rand::rng().random::<u32>()
            ),
            value: self.result.clone(),
            created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            label: if self.label.is_empty() {
                format!("Password {}", history.len() + 1)
            } else {
                self.label.clone()
            },
            length: self.result.chars().count(),
            strength: calculate_strength_score(&self.result),
            category: match self.password_type {
                PasswordType::Random => "Random".to_string(),
                PasswordType::Passphrase => "Passphrase".to_string(),
                PasswordType::Pattern => "Pattern".to_string(),
                PasswordType::Memorable => "Memorable".to_string(),
            },
            tags: vec![],
            is_favorite: false,
            usage_count: 0,
            last_used: None,
        };

        history.push(entry);
        if history.len() > 1000 {
            history.drain(0..history.len() - 1000);
        }
        save_history(history);

        if settings.auto_copy {
            if let Ok(clipboard) = clipboard {
                if clipboard.set_text(self.result.clone()).is_ok() {
                    self.copy_feedback = Some(Instant::now());
                }
            }
        }

        if settings.auto_clear {
            self.clear_timer = Some(Instant::now());
        }

        self.generation_time = Some(start_time);
        self.label.clear();
    }
}
