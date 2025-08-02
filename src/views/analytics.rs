use eframe::egui::Color32;
use eframe::egui::Ui;

use crate::{localization::Localization, models::PasswordEntry};

pub struct AnalyticsView;

impl AnalyticsView {
    pub fn show(ui: &mut Ui, localization: &Localization, history: &[PasswordEntry]) {
        ui.heading(&localization.get("analytics_title"));
        ui.separator();

        ui.horizontal(|ui| {
            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    ui.heading(history.len().to_string());
                    ui.label(&localization.get("total_passwords"));
                });
            });

            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    let favorites = history.iter().filter(|e| e.is_favorite).count();
                    ui.heading(favorites.to_string());
                    ui.label(&localization.get("favorites"));
                });
            });

            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    let avg_strength: f32 = if !history.is_empty() {
                        history.iter().map(|e| e.strength as f32).sum::<f32>()
                            / history.len() as f32
                    } else {
                        0.0
                    };
                    ui.heading(format!("{:.1}", avg_strength));
                    ui.label(&localization.get("avg_strength"));
                });
            });
        });

        ui.separator();

        ui.collapsing(&localization.get("strength_distribution"), |ui| {
            let mut strength_counts = [0; 5];

            for entry in history {
                let index = match entry.strength {
                    0..=20 => 0,
                    21..=40 => 1,
                    41..=60 => 2,
                    61..=80 => 3,
                    _ => 4,
                };
                strength_counts[index] += 1;
            }

            let labels = ["very_weak", "weak", "fair", "good", "excellent"];
            let colors = [
                Color32::from_rgb(220, 53, 69),
                Color32::from_rgb(253, 126, 20),
                Color32::from_rgb(255, 193, 7),
                Color32::from_rgb(25, 135, 84),
                Color32::from_rgb(13, 110, 253),
            ];

            for (i, &count) in strength_counts.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.colored_label(colors[i], &localization.get(labels[i]));
                    ui.label(count.to_string());
                });
            }
        });

        ui.collapsing(&localization.get("recent_activity"), |ui| {
            let recent: Vec<_> = history
                .iter()
                .filter(|e| e.last_used.is_some())
                .take(10)
                .collect();

            for entry in recent {
                ui.horizontal(|ui| {
                    ui.label(&entry.label);
                    if let Some(last_used) = &entry.last_used {
                        ui.small(last_used);
                    }
                });
            }
        });
    }
}
