use crate::app::states::app_state::AppState;
use crate::app::utils::locale::i18n;
use crate::views::components::alert::alert;
use crate::views::components::button::button::{Button, ButtonSize};
use crate::views::components::common::common::Variant;
use eframe::egui;

pub fn update_banner(ui: &mut egui::Ui, app: &mut AppState) {
    let version = match app.update_available.as_ref() {
        Some(info) => info.version.clone(),
        None => return,
    };
    let can_apply = app.can_apply_update();
    let busy = app.update_busy;
    let t = app.t();
    let title = i18n::Texts::with_version(&t.update_available, &version);
    let label;
    if busy {
        label = t.updating.as_str();
    } else {
        label = t.update.as_str();
    };

    alert::alert_with_actions(ui, Variant::Info, &title, &t.update_ready_body, |ui| {
        if Button::new(label)
            .variant(Variant::Primary)
            .size(ButtonSize::Small)
            .enabled(can_apply)
            .width(88.0)
            .show(ui)
            .clicked()
        {
            app.request_apply_update();
        }
    });

    ui.add_space(14.0);
}
