use crate::app::states::app_state::AppState;
use crate::app::states::redis_state::RedisStatus;
use crate::app::states::update_state::current_version;
use crate::app::utils::locale::i18n;
use crate::app::utils::ui::theme;
use eframe::egui::{
    self, Color32, CornerRadius, Image, RichText, Sense, Stroke, TextureHandle, Vec2,
};

pub fn app_header(ui: &mut egui::Ui, app: &mut AppState, logo: &TextureHandle) {
    let p = app.palette();
    let t = app.t();
    ui.horizontal(|ui| {
        ui.add(Image::new(logo).fit_to_exact_size(Vec2::splat(42.0)));
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.add_space(1.0);
            ui.label(
                RichText::new("Redis Manager")
                    .size(22.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(&t.app_subtitle)
                    .size(12.5)
                    .color(p.text_muted),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            connection_pill(ui, &app.status, p, &t.running, &t.stopped, &t.incomplete);
            ui.add_space(8.0);
            language_selector(ui, app, p);
            ui.add_space(6.0);
            theme_selector(ui, app, p);
            ui.add_space(6.0);
            version_label(ui, p);
        });
    });
}

fn version_label(ui: &mut egui::Ui, p: theme::Palette) {
    ui.label(
        RichText::new(format!("v{}", current_version()))
            .size(12.5)
            .color(p.text_muted),
    );
}

fn language_selector(ui: &mut egui::Ui, app: &mut AppState, p: theme::Palette) {
    let mut selected = app.language;
    egui::ComboBox::from_id_salt("header_language")
        .selected_text(RichText::new(selected.label()).size(12.5).color(p.text))
        .width(96.0)
        .show_ui(ui, |ui| {
            for option in i18n::Language::ALL {
                ui.selectable_value(&mut selected, option, option.label());
            }
        });
    if selected != app.language {
        app.set_language(selected);
    }
}

fn theme_selector(ui: &mut egui::Ui, app: &mut AppState, p: theme::Palette) {
    let mut selected = app.theme_preference;
    let language = app.language;
    egui::ComboBox::from_id_salt("header_theme")
        .selected_text(
            RichText::new(selected.label(language))
                .size(12.5)
                .color(p.text),
        )
        .width(86.0)
        .show_ui(ui, |ui| {
            for option in theme::ThemePreference::ALL {
                ui.selectable_value(&mut selected, option, option.label(language));
            }
        });
    if selected != app.theme_preference {
        app.set_theme_preference(ui.ctx(), selected);
    }
}

fn connection_pill(
    ui: &mut egui::Ui,
    status: &RedisStatus,
    p: theme::Palette,
    running: &str,
    stopped: &str,
    incomplete: &str,
) {
    let (label, fg, bg, border) = match status {
        RedisStatus::Running { .. } => {
            (running, p.success, p.pill_bg, Color32::from_rgb(40, 70, 48))
        }
        RedisStatus::Stopped => (stopped, p.danger, p.danger_soft, p.accent_border),
        RedisStatus::MissingInstall => (
            incomplete,
            p.warning,
            p.warning_soft,
            Color32::from_rgb(90, 70, 30),
        ),
    };

    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, fg);
                ui.label(RichText::new(label).size(13.0).strong().color(fg));
            });
        });
}

pub fn footer_status(ui: &mut egui::Ui, app: &AppState, message: &str) {
    let p = app.palette();
    let t = app.t();
    let text = if message.is_empty() {
        t.ready.clone()
    } else {
        message.to_string()
    };
    let color = if app.is_error_message(message) {
        p.danger
    } else {
        p.text_dim
    };
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}
