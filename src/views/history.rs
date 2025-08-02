use arboard::Clipboard;
use chrono::Local;
use eframe::egui::Ui;
use std::time::Instant;

use crate::{
    localization::Localization, models::PasswordEntry, storage::save_history,
    utils::strength_to_text,
};

pub struct HistoryView {
    pub search_filter: String,
    pub show_favorites_only: bool,
    pub copy_feedback: Option<Instant>,
}

impl Default for HistoryView {
    fn default() -> Self {
        Self {
            search_filter: String::new(),
            show_favorites_only: false,
            copy_feedback: None,
        }
    }
}

impl HistoryView {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        localization: &Localization,
        history: &mut Vec<PasswordEntry>,
        clipboard: &mut Result<Clipboard, arboard::Error>,
    ) {
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.search_filter);
            ui.label("🔍");

            if ui
                .button("⭐")
                .on_hover_text(&localization.get("favorites_only"))
                .clicked()
            {
                self.show_favorites_only = !self.show_favorites_only;
            }

            if ui
                .button("🗑")
                .on_hover_text(&localization.get("clear_all"))
                .clicked()
            {
                history.clear();
                save_history(history);
            }
        });

        ui.separator();

        eframe::egui::ScrollArea::vertical().show(ui, |ui| {
            let filtered_indices: Vec<usize> = history
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    let matches_search = self.search_filter.is_empty()
                        || entry
                            .label
                            .to_lowercase()
                            .contains(&self.search_filter.to_lowercase())
                        || entry.tags.iter().any(|tag| {
                            tag.to_lowercase()
                                .contains(&self.search_filter.to_lowercase())
                        });

                    let matches_favorite = !self.show_favorites_only || entry.is_favorite;

                    matches_search && matches_favorite
                })
                .map(|(index, _)| index)
                .collect();

            for &index in filtered_indices.iter().rev() {
                let entry = history[index].clone();
                self.show_history_entry(ui, &entry, index, localization, history, clipboard);
                ui.separator();
            }

            if filtered_indices.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(&localization.get("no_entries"));
                });
            }
        });
    }

    fn show_history_entry(
        &mut self,
        ui: &mut Ui,
        entry: &PasswordEntry,
        index: usize,
        localization: &Localization,
        history: &mut Vec<PasswordEntry>,
        clipboard: &mut Result<Clipboard, arboard::Error>,
    ) {
        ui.horizontal(|ui| {
            let star_icon = if entry.is_favorite { "⭐" } else { "☆" };
            if ui.button(star_icon).clicked() {
                history[index].is_favorite = !history[index].is_favorite;
                save_history(history);
            }

            if ui.button("📋").clicked() {
                if let Ok(clipboard) = clipboard {
                    if clipboard.set_text(entry.value.clone()).is_ok() {
                        self.copy_feedback = Some(Instant::now());
                        history[index].usage_count += 1;
                        history[index].last_used =
                            Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
                        save_history(history);
                    }
                }
            }

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.strong(&entry.label);
                    let (strength_text, strength_color) =
                        strength_to_text(entry.strength, localization);
                    ui.colored_label(strength_color, &strength_text);
                });

                ui.horizontal(|ui| {
                    ui.small(format!("🕐 {}", entry.created_at));
                    ui.small(format!("📏 {}", entry.length));
                    if entry.usage_count > 0 {
                        ui.small(format!("🔄 {}", entry.usage_count));
                    }
                });

                if !entry.tags.is_empty() {
                    ui.horizontal(|ui| {
                        for tag in &entry.tags {
                            ui.small(format!("#{}", tag));
                        }
                    });
                }
            });
        });
    }
}
