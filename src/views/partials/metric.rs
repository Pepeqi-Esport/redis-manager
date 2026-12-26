use crate::app::states::app_state::AppState;
use crate::app::states::redis_state::RedisStatus;
use crate::config::app as app_config;
use crate::views::components::alert::alert;
use crate::views::components::card::card;
use crate::views::components::common::common::Variant;
use crate::views::components::list_group::list_group;
use eframe::egui;

pub fn metric_panel(ui: &mut egui::Ui, app: &AppState) {
    let t = app.t();
    let (port, running) = match &app.status {
        RedisStatus::Running { port, .. } => (*port, true),
        RedisStatus::Stopped => (app_config::DEFAULT_REDIS_PORT, false),
        RedisStatus::MissingInstall => (app_config::DEFAULT_REDIS_PORT, false),
    };

    let status_text;
    let status_variant;
    if running {
        status_text = t.on.as_str();
        status_variant = Variant::Success;
    } else {
        status_text = t.off.as_str();
        status_variant = Variant::Secondary;
    }

    let port_text = port.to_string();
    card::card(ui, &t.metric, |ui| {
        ui.set_min_height(160.0);
        list_group::list_group_details(
            ui,
            &[
                (t.redis.as_str(), status_text, Some(status_variant)),
                (t.host.as_str(), app_config::DEFAULT_REDIS_HOST, None),
                (t.port.as_str(), port_text.as_str(), None),
            ],
        );
    });
}

pub fn metric_panel_missing(ui: &mut egui::Ui, app: &AppState) {
    let t = app.t();
    card::card(ui, &t.runtime_missing_title, |ui| {
        alert::alert(ui, Variant::Danger, "", &t.runtime_missing_body, false);
    });
}
