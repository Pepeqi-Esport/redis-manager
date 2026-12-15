#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod config;
mod views;

use crate::app::helpers::{logo_helper, path_helper, time_helper};
use crate::app::states::autostart_state;
use crate::app::utils::ui::fonts;
use crate::config::app as app_config;
use crate::views::pages::home::index_page::HomePage;
use eframe::egui;

fn main() -> eframe::Result<()> {
    path_helper::ensure_sidecar_config_files();

    if std::env::args()
        .skip(1)
        .any(|arg| arg == app_config::AUTOSTART_ARG)
    {
        match autostart_state::run_autostart() {
            Ok(()) => {
                let _ = time_helper::write_autostart_log("Auto start successful");
                std::process::exit(0);
            }

            Err(err) => {
                let _ = time_helper::write_autostart_log(&format!("Auto start failed: {err}"));
                std::process::exit(1);
            }
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(app_config::APP_TITLE)
            .with_icon(logo_helper::load_window_icon())
            .with_inner_size(app_config::WINDOW_INNER_SIZE)
            .with_min_inner_size(app_config::WINDOW_MIN_INNER_SIZE),
        ..Default::default()
    };

    eframe::run_native(
        app_config::APP_TITLE,
        options,
        Box::new(|cc| {
            fonts::install(&cc.egui_ctx);
            Ok(Box::new(HomePage::new(cc)))
        }),
    )
}
