use arboard::Clipboard;
use chrono::{Local, Timelike};
use eframe::{egui, App};
use std::time::Duration;

use crate::{
    fonts::setup_fonts,
    localization::Localization,
    models::{AppSettings, PasswordEntry, ViewMode},
    storage::{load_history, load_settings, save_history, save_settings},
    views::{
        analytics::AnalyticsView, generate::GenerateView, history::HistoryView,
        settings::SettingsView,
    },
};

pub struct SuperPassApp {
    // Core state
    history: Vec<PasswordEntry>,
    clipboard: Result<Clipboard, arboard::Error>,
    settings: AppSettings,
    localization: Localization,

    // UI state
    current_view: ViewMode,
    show_clear_data_dialog: bool,

    // View components
    generate_view: GenerateView,
    history_view: HistoryView,
}

impl Default for SuperPassApp {
    fn default() -> Self {
        let settings = load_settings();
        let localization = Localization::new(settings.language.clone());

        Self {
            history: load_history(),
            clipboard: Clipboard::new(),
            localization,
            settings,
            current_view: ViewMode::Generate,
            show_clear_data_dialog: false,
            generate_view: GenerateView::default(),
            history_view: HistoryView::default(),
        }
    }
}

impl App for SuperPassApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Setup fonts for Vietnamese support
        setup_fonts(ctx);

        // Update localization if language changed
        if self.localization.current_lang != self.settings.language {
            self.localization = Localization::new(self.settings.language.clone());
        }

        // Apply theme
        match self.settings.theme {
            crate::models::Theme::Dark => ctx.set_visuals(egui::Visuals::dark()),
            crate::models::Theme::Light => ctx.set_visuals(egui::Visuals::light()),
            crate::models::Theme::Auto => {
                let hour = Local::now().hour();
                if hour >= 6 && hour < 18 {
                    ctx.set_visuals(egui::Visuals::light());
                } else {
                    ctx.set_visuals(egui::Visuals::dark());
                }
            }
        }

        // Auto-clear timer
        if let Some(clear_time) = self.generate_view.clear_timer {
            if clear_time.elapsed() > Duration::from_secs(self.settings.clear_after_seconds) {
                self.generate_view.result.clear();
                self.generate_view.clear_timer = None;
            }
        }

        // Main UI
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(&self.localization.get("app_title"));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(
                        &mut self.current_view,
                        ViewMode::Settings,
                        &self.localization.get("settings"),
                    );
                    ui.selectable_value(
                        &mut self.current_view,
                        ViewMode::Analytics,
                        &self.localization.get("analytics"),
                    );
                    ui.selectable_value(
                        &mut self.current_view,
                        ViewMode::History,
                        &self.localization.get("history"),
                    );
                    ui.selectable_value(
                        &mut self.current_view,
                        ViewMode::Generate,
                        &self.localization.get("generate"),
                    );
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(
                egui::Layout::top_down_justified(egui::Align::Center),
                |ui| match self.current_view {
                    ViewMode::Generate => {
                        self.generate_view.show(
                            ui,
                            &self.localization,
                            &mut self.settings,
                            &mut self.history,
                            &mut self.clipboard,
                        );
                    }
                    ViewMode::History => {
                        self.history_view.show(
                            ui,
                            &self.localization,
                            &mut self.history,
                            &mut self.clipboard,
                        );
                    }
                    ViewMode::Analytics => {
                        AnalyticsView::show(ui, &self.localization, &self.history);
                    }
                    ViewMode::Settings => {
                        SettingsView::show(
                            ui,
                            &self.localization,
                            &mut self.settings,
                            &mut self.show_clear_data_dialog,
                            &mut self.history,
                        );
                    }
                },
            );
        });

        // Clear data confirmation dialog
        if self.show_clear_data_dialog {
            egui::Window::new(self.localization.get("confirm_delete_title"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading(self.localization.get("confirm_delete_title"));
                        ui.add_space(10.0);
                        ui.label(self.localization.get("confirm_delete_msg1"));
                        ui.label(self.localization.get("confirm_delete_msg2"));
                        ui.add_space(20.0);

                        ui.horizontal(|ui| {
                            if ui.button(self.localization.get("cancel")).clicked() {
                                self.show_clear_data_dialog = false;
                            }

                            ui.add_space(20.0);

                            if ui
                                .add_sized(
                                    [120.0, 30.0],
                                    eframe::egui::Button::new(self.localization.get("delete_all")),
                                )
                                .clicked()
                            {
                                // Clear all data
                                self.history.clear();
                                self.settings = AppSettings::default();
                                save_history(&self.history);
                                save_settings(&self.settings);
                                self.show_clear_data_dialog = false;
                            }
                        });
                    });
                });
        }

        // Auto-refresh for timers
        if self.generate_view.copy_feedback.is_some() || self.generate_view.clear_timer.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
