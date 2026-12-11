use crate::app::states::app_state::AppState;
use crate::views::layouts::main_layout;
use eframe::egui;

pub struct HomePage {
    state: AppState,
}

impl HomePage {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: AppState::new(cc),
        }
    }
}

impl eframe::App for HomePage {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.state.tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        main_layout(ui, &mut self.state);
    }
}
