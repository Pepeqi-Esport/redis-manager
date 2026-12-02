use crate::app::services::redis_ctl_service::RedisStatus;
use crate::app::utils::DEFAULT_REDIS_PORT;
use crate::views::components::widgets::{metric_row, section_card};
use crate::views::pages::HomePage;
use eframe::egui;

pub fn service_panel(ui: &mut egui::Ui, app: &HomePage) {
    let p = app.palette();
    let t = app.t();
    let (port, pid_text, running) = match &app.status {
        RedisStatus::Running { pid, port } => (
            *port,
            pid.map(|id| id.to_string())
                .unwrap_or_else(|| "n/a".into()),
            true,
        ),
        RedisStatus::Stopped => (DEFAULT_REDIS_PORT, "—".into(), false),
        RedisStatus::MissingInstall => (DEFAULT_REDIS_PORT, "—".into(), false),
    };

    section_card(ui, p, t.service, |ui| {
        ui.set_min_height(160.0);
        metric_row(
            ui,
            p,
            t.redis,
            if running { t.on } else { t.off },
            true,
        );
        ui.add_space(8.0);
        metric_row(ui, p, t.port, &port.to_string(), false);
        ui.add_space(8.0);
        metric_row(ui, p, t.pid, &pid_text, false);
    });
}

pub fn service_panel_missing(ui: &mut egui::Ui, app: &HomePage) {
    let p = app.palette();
    let t = app.t();
    egui::Frame::new()
        .fill(p.card)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(t.runtime_missing_title)
                    .size(12.5)
                    .color(p.text_muted),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(t.runtime_missing_body)
                    .size(13.0)
                    .color(p.danger),
            );
        });
}
