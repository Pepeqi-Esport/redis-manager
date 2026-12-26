use crate::app::states::app_state::AppState;
use crate::views::components::common::common::{self, Variant};
use crate::views::partials::{header, metric, settings, update_banner};
use eframe::egui;

pub fn main_layout(ui: &mut egui::Ui, state: &mut AppState) {
    let c = common::colors(ui);
    let bg;
    if state.resolved_dark {
        bg = common::mix(Variant::Dark.color(), egui::Color32::BLACK, 0.2);
    } else {
        bg = c.subtle;
    }

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(bg)
                .inner_margin(egui::Margin::symmetric(20, 18)),
        )
        .show(ui, |ui| {
            let logo = state.logo.clone();
            header::app_header(ui, state, &logo);
            ui.add_space(14.0);
            update_banner::update_banner(ui, state);
            ui.add_space(4.0);

            let available = ui.available_width();
            let gap = 14.0;
            let col_w = ((available - gap) * 0.5).max(260.0);
            let footer_reserve = 56.0_f32;
            let columns_h = (ui.available_height() - footer_reserve).max(200.0);

            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, columns_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        if state.paths.is_some() {
                            metric::metric_panel(ui, state);
                        } else {
                            metric::metric_panel_missing(ui, state);
                        }
                    },
                );

                ui.add_space(gap);

                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, columns_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        settings::settings_panel(ui, state);
                    },
                );
            });

            ui.add_space(14.0);
            header::footer_status(ui, state, &state.last_message.clone());
        });
}
