use crate::app::states::app_state::AppState;
use crate::app::states::redis_state::RedisStatus;
use crate::app::states::worker_state::UiAction;
use crate::views::components::button::button::{Button, ButtonSize};
use crate::views::components::card::card;
use crate::views::components::common::common;
use crate::views::components::form::choice;
use eframe::egui::{self, RichText};

pub fn settings_panel(ui: &mut egui::Ui, app: &mut AppState) {
    let t = app.t();
    card::card(ui, &t.settings, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&t.redis_service)
                    .size(14.0)
                    .color(common::colors(ui).text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let running = matches!(app.status, RedisStatus::Running { .. });
                let can_toggle = !app.busy
                    && app.paths.as_ref().is_some_and(|paths| paths.exists())
                    && !matches!(app.status, RedisStatus::MissingInstall);
                let mut on = running;
                ui.add_enabled_ui(can_toggle, |ui| {
                    if choice::switch(ui, &mut on, "").changed() {
                        if on {
                            app.request(UiAction::Start);
                        } else {
                            app.request(UiAction::Stop);
                        }
                    }
                });
            });
        });

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&t.launch_on_startup)
                    .size(14.0)
                    .color(common::colors(ui).text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut enabled = app.autostart_enabled;
                ui.add_enabled_ui(!app.autostart_busy && app.paths.is_some(), |ui| {
                    if choice::switch(ui, &mut enabled, "").changed() {
                        app.request(UiAction::SetAutostart(enabled));
                        app.autostart_enabled = !enabled;
                    }
                });
            });
        });

        ui.add_space(12.0);
        ui.label(
            RichText::new(&t.startup_hint)
                .size(12.0)
                .color(common::colors(ui).muted),
        );

        ui.add_space(14.0);
        let update_label;
        if app.update_busy {
            update_label = t.checking_for_updates.as_str();
        } else {
            update_label = t.check_for_updates.as_str();
        }
        if Button::new(update_label)
            .variant(common::Variant::Primary)
            .outline()
            .size(ButtonSize::Medium)
            .enabled(!app.update_busy)
            .full_width()
            .show(ui)
            .clicked()
        {
            app.request(UiAction::CheckUpdate { silent: false });
        }
    });
}
