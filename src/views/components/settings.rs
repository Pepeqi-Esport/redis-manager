use crate::app::services::redis_ctl_service::RedisStatus;
use crate::app::services::worker_service::UiAction;
use crate::views::components::widgets::{accent_toggle, section_card, toggle_row};
use crate::views::pages::HomePage;
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};

pub fn settings_panel(ui: &mut egui::Ui, app: &mut HomePage) {
    let p = app.palette();
    let t = app.t();
    section_card(ui, p, t.settings, |ui| {
        toggle_row(ui, p, t.redis_service, |ui| {
            let running = matches!(app.status, RedisStatus::Running { .. });
            let can_toggle = !app.busy
                && app.paths.as_ref().is_some_and(|paths| paths.exists())
                && !matches!(app.status, RedisStatus::MissingInstall);
            let mut on = running;
            ui.add_enabled_ui(can_toggle, |ui| {
                if accent_toggle(ui, p, &mut on) {
                    if on {
                        app.request(UiAction::Start);
                    } else {
                        app.request(UiAction::Stop);
                    }
                }
            });
        });

        ui.add_space(12.0);

        toggle_row(ui, p, t.launch_on_startup, |ui| {
            let mut enabled = app.autostart_enabled;
            ui.add_enabled_ui(!app.autostart_busy && app.paths.is_some(), |ui| {
                if accent_toggle(ui, p, &mut enabled) {
                    app.request(UiAction::SetAutostart(enabled));
                    app.autostart_enabled = !enabled;
                }
            });
        });

        ui.add_space(12.0);
        ui.label(
            RichText::new(t.startup_hint)
                .size(12.0)
                .color(p.text_dim),
        );

        ui.add_space(14.0);
        let update_label = if app.update_busy {
            t.checking_for_updates
        } else {
            t.check_for_updates
        };
        if ui
            .add_enabled(
                !app.update_busy,
                egui::Button::new(RichText::new(update_label).size(13.0).color(p.accent))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, p.accent_border))
                    .min_size(Vec2::new(ui.available_width(), 34.0)),
            )
            .clicked()
        {
            app.request(UiAction::CheckUpdate { silent: false });
        }
    });
}
