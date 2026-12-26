use crate::app::states::app_state::AppState;
use crate::app::states::redis_state::RedisStatus;
use crate::app::states::update_state::current_version;
use crate::app::utils::locale::i18n;
use crate::app::utils::ui::theme;
use crate::views::components::alert::alert;
use crate::views::components::badge::badge;
use crate::views::components::common::common::{self, Variant};
use crate::views::components::form::select;
use crate::views::components::spinner::spinner;
use eframe::egui::{self, Image, RichText, TextureHandle, Vec2};

pub fn app_header(ui: &mut egui::Ui, app: &mut AppState, logo: &TextureHandle) {
    let c = common::colors(ui);
    let t = app.t();
    ui.horizontal(|ui| {
        ui.add(Image::new(logo).fit_to_exact_size(Vec2::splat(42.0)));
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new("Redis Manager")
                    .size(22.0)
                    .strong()
                    .color(c.text),
            );
            ui.label(RichText::new(&t.app_subtitle).size(12.5).color(c.muted));
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            connection_badge(ui, &app.status, &t.running, &t.stopped, &t.incomplete);
            language_selector(ui, app);
            theme_selector(ui, app);
            ui.label(
                RichText::new(format!("v{}", current_version()))
                    .size(12.5)
                    .color(c.muted),
            );
        });
    });
}

fn language_selector(ui: &mut egui::Ui, app: &mut AppState) {
    let mut selected = app.language;
    let mut options = Vec::new();
    for option in i18n::Language::ALL {
        options.push((option, option.label()));
    }

    let mut changed = false;
    ui.allocate_ui_with_layout(
        Vec2::new(108.0, 36.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(108.0);
            changed = select::select(ui, "header_language", "", &mut selected, &options);
        },
    );
    if changed {
        app.set_language(selected);
    }
}

fn theme_selector(ui: &mut egui::Ui, app: &mut AppState) {
    let mut selected = app.theme_preference;
    let language = app.language;
    let mut options = Vec::new();
    for option in theme::ThemePreference::ALL {
        options.push((option, option.label(language)));
    }

    let mut changed = false;
    ui.allocate_ui_with_layout(
        Vec2::new(100.0, 36.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(100.0);
            changed = select::select(ui, "header_theme", "", &mut selected, &options);
        },
    );
    if changed {
        app.set_theme_preference(ui.ctx(), selected);
    }
}

fn connection_badge(
    ui: &mut egui::Ui,
    status: &RedisStatus,
    running: &str,
    stopped: &str,
    incomplete: &str,
) {
    let label;
    let variant;
    match status {
        RedisStatus::Running { .. } => {
            label = running;
            variant = Variant::Success;
        }
        RedisStatus::Stopped => {
            label = stopped;
            variant = Variant::Danger;
        }
        RedisStatus::MissingInstall => {
            label = incomplete;
            variant = Variant::Warning;
        }
    }
    badge::subtle_badge(ui, label, variant);
}

pub fn footer_status(ui: &mut egui::Ui, app: &AppState, message: &str) {
    let t = app.t();
    let text;
    if message.is_empty() {
        text = t.ready.as_str();
    } else {
        text = message;
    }

    if app.is_error_message(message) {
        alert::alert(ui, Variant::Danger, "", text, false);
    } else if app.busy || app.autostart_busy {
        spinner::loading(ui, text);
    } else {
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .size(12.5)
                    .color(common::colors(ui).muted),
            )
            .wrap(),
        );
    }
}
