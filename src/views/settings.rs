use eframe::egui::Ui;

use crate::{
    localization::Localization,
    models::{AppSettings, Language, PasswordEntry, Theme},
    storage::save_settings,
};

pub struct SettingsView;

impl SettingsView {
    pub fn show(
        ui: &mut Ui,
        localization: &Localization,
        settings: &mut AppSettings,
        show_clear_data_dialog: &mut bool,
        _history: &mut Vec<PasswordEntry>,
    ) {
        ui.heading(&localization.get("settings_title"));
        ui.separator();

        eframe::egui::ScrollArea::vertical().show(ui, |ui| {
            ui.collapsing(&localization.get("appearance"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(&localization.get("language"));
                    ui.selectable_value(
                        &mut settings.language,
                        Language::English,
                        &localization.get("english"),
                    );
                    ui.selectable_value(
                        &mut settings.language,
                        Language::Vietnamese,
                        &localization.get("vietnamese"),
                    );
                });

                ui.horizontal(|ui| {
                    ui.label(&localization.get("theme"));
                    ui.selectable_value(
                        &mut settings.theme,
                        Theme::Dark,
                        &localization.get("dark"),
                    );
                    ui.selectable_value(
                        &mut settings.theme,
                        Theme::Light,
                        &localization.get("light"),
                    );
                    ui.selectable_value(
                        &mut settings.theme,
                        Theme::Auto,
                        &localization.get("auto"),
                    );
                });

                ui.checkbox(
                    &mut settings.show_strength_bar,
                    &localization.get("show_strength"),
                );
                ui.checkbox(
                    &mut settings.compact_mode,
                    &localization.get("compact_mode"),
                );
            });

            ui.collapsing(&localization.get("behavior"), |ui| {
                ui.checkbox(&mut settings.auto_copy, &localization.get("auto_copy"));
                ui.checkbox(&mut settings.auto_clear, &localization.get("auto_clear"));

                if settings.auto_clear {
                    ui.add(
                        eframe::egui::Slider::new(&mut settings.clear_after_seconds, 5..=300)
                            .text(&localization.get("clear_after")),
                    );
                }

                ui.add(
                    eframe::egui::Slider::new(&mut settings.default_length, 4..=128)
                        .text(&localization.get("default_length")),
                );
            });

            ui.collapsing(&localization.get("character_options"), |ui| {
                ui.checkbox(
                    &mut settings.password_options.include_uppercase,
                    &localization.get("uppercase"),
                );
                ui.checkbox(
                    &mut settings.password_options.include_lowercase,
                    &localization.get("lowercase"),
                );
                ui.checkbox(
                    &mut settings.password_options.include_numbers,
                    &localization.get("numbers"),
                );
                ui.checkbox(
                    &mut settings.password_options.include_symbols,
                    &localization.get("symbols"),
                );
                ui.checkbox(
                    &mut settings.password_options.exclude_ambiguous,
                    &localization.get("exclude_ambiguous"),
                );
                ui.checkbox(
                    &mut settings.password_options.exclude_similar,
                    &localization.get("exclude_similar"),
                );
            });

            ui.separator();

            ui.horizontal(|ui| {
                if ui.button(&localization.get("save_settings")).clicked() {
                    save_settings(settings);
                }

                if ui.button(&localization.get("reset_defaults")).clicked() {
                    *settings = AppSettings::default();
                }
            });
        });

        ui.add_space(20.0);
        ui.separator();
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.allocate_space(eframe::egui::vec2(ui.available_width() * 0.3, 0.0));

            if ui
                .add_sized(
                    [ui.available_width() * 0.4, 50.0],
                    eframe::egui::Button::new(&localization.get("clear_all_data")),
                )
                .clicked()
            {
                *show_clear_data_dialog = true;
            }

            ui.allocate_space(eframe::egui::vec2(ui.available_width() * 0.3, 0.0));
        });

        ui.add_space(10.0);
        ui.centered_and_justified(|ui| {
            ui.small(&localization.get("confirm_delete_msg2"));
        });
    }
}
