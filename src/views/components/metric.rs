use crate::app::states::app_state::AppState;
use crate::app::states::redis_state::RedisStatus;
use crate::config::app as app_config;
use crate::views::components::widgets::{metric_row, section_card};
use eframe::egui;

pub fn metric_panel(ui: &mut egui::Ui, app: &AppState) {
    let p = app.palette();
    let t = app.t();
    let (port, running) = match &app.status {
        RedisStatus::Running { port, .. } => (*port, true),
        RedisStatus::Stopped => (app_config::DEFAULT_REDIS_PORT, false),
        RedisStatus::MissingInstall => (app_config::DEFAULT_REDIS_PORT, false),
    };

    let status_text = if running {
        t.on.as_str()
    } else {
        t.off.as_str()
    };

    section_card(ui, p, &t.metric, |ui| {
        ui.set_min_height(160.0);
        metric_row(ui, p, &t.redis, status_text, true);
        ui.add_space(8.0);
        metric_row(ui, p, &t.host, app_config::DEFAULT_REDIS_HOST, false);
        ui.add_space(8.0);
        metric_row(ui, p, &t.port, &port.to_string(), false);
    });
}

pub fn metric_panel_missing(ui: &mut egui::Ui, app: &AppState) {
    let p = app.palette();
    let t = app.t();
    egui::Frame::new()
        .fill(p.card)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(&t.runtime_missing_title)
                    .size(12.5)
                    .color(p.text_muted),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(&t.runtime_missing_body)
                    .size(13.0)
                    .color(p.danger),
            );
        });
}
