use crate::app::services::redis_ctl_service::RedisStatus;
use crate::views::components::widgets::section_card;
use crate::views::pages::HomePage;
use eframe::egui::{self, RichText};

pub fn live_status_panel(ui: &mut egui::Ui, app: &HomePage) {
    let p = app.palette();
    let t = app.t();
    let (title, big, foot, color) = match &app.status {
        RedisStatus::Running { port, .. } => (
            t.redis_status,
            t.status_running,
            format!("{} {port}", t.redis_port),
            p.success,
        ),
        RedisStatus::Stopped => (t.redis_status, t.status_stopped, t.redis_idle.to_string(), p.danger),
        RedisStatus::MissingInstall => (
            t.redis_status,
            t.status_missing,
            t.runtime_not_found.to_string(),
            p.warning,
        ),
    };

    section_card(ui, p, t.live_status, |ui| {
        ui.set_min_height(160.0);
        ui.label(RichText::new(title).size(13.0).color(p.text_muted));
        ui.add_space(10.0);
        ui.label(RichText::new(big).size(34.0).strong().color(color));
        ui.add_space(8.0);
        ui.label(RichText::new(foot).size(12.0).color(p.text_dim));

        if app.busy || app.autostart_busy {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(t.working).size(12.5).color(p.text_muted));
            });
        }
    });
}
