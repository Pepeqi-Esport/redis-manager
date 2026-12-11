use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::imageops::FilterType;

/// Logo untuk ditampilkan di UI (berasal dari `assets/images/logo.png`).
const UI_LOGO_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/logo-ui-256.png"));

/// Icon window / taskbar (berasal dari `assets/images/logo.ico` -> `assets/images/logo-256.png`).
const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../../assets/images/logo-256.png");

fn load_rgba_pixels(bytes: &[u8], side_px: u32, label: &str) -> (Vec<u8>, u32, u32) {
    let loaded = image::load_from_memory(bytes);

    let decoded = match loaded {
        Ok(img) => img,
        Err(_) => panic!("gagal load {label}"),
    };

    let rgba_image = decoded.into_rgba8();

    let already_correct_size = rgba_image.width() == side_px && rgba_image.height() == side_px;

    let final_image = if already_correct_size {
        rgba_image
    } else {
        image::imageops::resize(&rgba_image, side_px, side_px, FilterType::Lanczos3)
    };

    let width = final_image.width();
    let height = final_image.height();
    let pixels = final_image.into_raw();

    (pixels, width, height)
}

pub fn load_window_icon() -> egui::IconData {
    let (pixels, width, height) = load_rgba_pixels(WINDOW_ICON_PNG, 256, "logo-256.png");

    egui::IconData {
        rgba: pixels,
        width,
        height,
    }
}

/// Texture logo untuk ditampilkan di UI (panggil sekali saat `AppState::new`).
pub fn load_logo_texture(egui_ctx: &egui::Context) -> TextureHandle {
    let (pixels, width, height) = load_rgba_pixels(UI_LOGO_PNG, 256, "logo.png");

    let size = [width as usize, height as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, &pixels);

    egui_ctx.load_texture("redis_manager_logo", color_image, TextureOptions::LINEAR)
}
