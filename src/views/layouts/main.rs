use crate::app::states::app_state::AppState;
use crate::views::components::{
    app_header, footer_status, metric_panel, metric_panel_missing, settings_panel, update_banner,
};
use eframe::egui;

pub fn main_layout(ui: &mut egui::Ui, state: &mut AppState) {
    let bg = state.palette().bg;

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(bg)
                .inner_margin(egui::Margin::symmetric(20, 18)),
        )
        .show(ui, |ui| {
            let logo = state.logo.clone();
            app_header(ui, state, &logo);
            ui.add_space(14.0);
            update_banner(ui, state);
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
                            metric_panel(ui, state);
                        } else {
                            metric_panel_missing(ui, state);
                        }
                    },
                );

                ui.add_space(gap);

                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, columns_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        settings_panel(ui, state);
                    },
                );
            });

            ui.add_space(14.0);
            footer_status(ui, state, &state.last_message.clone());
        });
}
