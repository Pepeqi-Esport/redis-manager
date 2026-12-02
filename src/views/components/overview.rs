use crate::app::services::redis_ctl_service::{RedisPaths, RedisStatus};
use crate::app::utils::DEFAULT_REDIS_PORT;
use crate::views::components::widgets::{overview_row, section_card};
use crate::views::pages::HomePage;
use eframe::egui;

pub fn overview_panel(ui: &mut egui::Ui, app: &HomePage, paths: Option<&RedisPaths>) {
    let p = app.palette();
    let t = app.t();
    let (host, port, pid) = match &app.status {
        RedisStatus::Running { pid, port } => (
            "127.0.0.1".to_string(),
            port.to_string(),
            pid.map(|id| id.to_string())
                .unwrap_or_else(|| "n/a".into()),
        ),
        _ => (
            "127.0.0.1".into(),
            DEFAULT_REDIS_PORT.to_string(),
            "—".into(),
        ),
    };

    let runtime = paths
        .map(|paths| paths.root.display().to_string())
        .unwrap_or_else(|| t.not_found.into());
    let runtime_short = if runtime.len() > 28 {
        format!("…{}", &runtime[runtime.len().saturating_sub(24)..])
    } else {
        runtime
    };
    let host_port = format!("{host}:{port}");

    section_card(ui, p, t.overview, |ui| {
        overview_row(ui, p, t.host, &host_port);
        ui.add_space(10.0);
        overview_row(ui, p, t.pid, &pid);
        ui.add_space(10.0);
        overview_row(ui, p, t.runtime, &runtime_short);
    });
}
