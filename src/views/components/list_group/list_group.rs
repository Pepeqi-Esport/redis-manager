use crate::views::components::common::common::{accent_text, colors, mix, stroke, Variant};
use eframe::egui::{self, Color32, RichText};

pub fn list_group(
    ui: &mut egui::Ui,
    items: &[&str],
    selected: &mut Option<usize>,
) -> Option<usize> {
    let c = colors(ui);
    let mut clicked = None;
    egui::Frame::NONE
        .stroke(stroke(c.border))
        .corner_radius(6)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, item) in items.iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 38.0),
                    egui::Sense::click(),
                );
                let mut fill = c.surface;
                let mut text = c.text;
                if *selected == Some(index) {
                    fill = Variant::Primary.color();
                    text = Color32::WHITE;
                } else if response.hovered() || response.has_focus() {
                    fill = mix(c.surface, Variant::Primary.color(), 0.1);
                }
                ui.painter().rect_filled(rect, 0, fill);
                if index > 0 {
                    ui.painter()
                        .hline(rect.x_range(), rect.top(), stroke(c.border));
                }
                let text_rect = rect.shrink2(egui::vec2(12.0, 0.0));
                ui.painter()
                    .with_clip_rect(text_rect.intersect(ui.clip_rect()))
                    .text(
                        text_rect.left_center(),
                        egui::Align2::LEFT_CENTER,
                        *item,
                        egui::FontId::proportional(14.0),
                        text,
                    );
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(RichText::new(*item))
                    .clicked()
                {
                    *selected = Some(index);
                    clicked = Some(index);
                }
            }
        });
    clicked
}

/// A single list item with an icon. Returns the response so callers can handle clicks.
pub fn list_group_item(
    ui: &mut egui::Ui,
    icon: &egui::TextureHandle,
    label: &str,
    selected: bool,
) -> egui::Response {
    let c = colors(ui);
    let width = ui.available_width().max(40.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());

    let mut text = c.text;
    if selected {
        ui.painter().rect_filled(rect, 6, Variant::Primary.color());
        text = Color32::WHITE;
    } else if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 6, mix(c.surface, Variant::Primary.color(), 0.1));
    }

    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 10.0, rect.center().y - 8.0),
        egui::vec2(16.0, 16.0),
    );
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.image(
        icon.id(),
        icon_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    painter.text(
        egui::pos2(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(14.0),
        text,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}

/// Displays label and value pairs. A variant changes the color of the value.
pub fn list_group_details(ui: &mut egui::Ui, items: &[(&str, &str, Option<Variant>)]) {
    let c = colors(ui);
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(stroke(c.border))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, (label, value, variant)) in items.iter().enumerate() {
                if index > 0 {
                    let (line, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter()
                        .hline(line.x_range(), line.center().y, stroke(c.border));
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 44.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_height(44.0);
                        ui.label(RichText::new(*label).size(14.0).color(c.muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut color = c.text;
                            if let Some(variant) = variant {
                                color = accent_text(ui, *variant);
                            }
                            ui.label(RichText::new(*value).size(14.0).strong().color(color));
                        });
                    },
                );
            }
        });
}
