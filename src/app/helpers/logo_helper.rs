use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::imageops::FilterType;
use image::{Rgba, RgbaImage};

/// Logo untuk ditampilkan di UI (langsung dari `assets/images/logo.png`).
const UI_LOGO_PNG: &[u8] = include_bytes!("../../../assets/images/logo.png");

/// Icon window / taskbar (langsung dari `assets/images/logo.ico`).
const WINDOW_ICON_ICO: &[u8] = include_bytes!("../../../assets/images/logo.ico");

fn decode_rgba(bytes: &[u8], label: &str) -> RgbaImage {
    let loaded = image::load_from_memory(bytes);

    match loaded {
        Ok(img) => img.into_rgba8(),
        Err(_) => panic!("gagal load {label}"),
    }
}

fn opaque_bounds(image: &RgbaImage, alpha_min: u8) -> Option<(u32, u32, u32, u32)> {
    let width = image.width();
    let height = image.height();
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0_u32;
    let mut max_y = 0_u32;
    let mut found = false;

    for y in 0..height {
        for x in 0..width {
            let pixel = image.get_pixel(x, y);
            if pixel[3] > alpha_min {
                if x < min_x {
                    min_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                if x > max_x {
                    max_x = x;
                }
                if y > max_y {
                    max_y = y;
                }
                found = true;
            }
        }
    }

    if found {
        Some((min_x, min_y, max_x, max_y))
    } else {
        None
    }
}

/// Crop padding transparan, lalu scale agar logo memenuhi hampir seluruh kanvas icon.
fn fit_icon_to_canvas(source: &RgbaImage, side_px: u32) -> RgbaImage {
    let cropped = match opaque_bounds(source, 10) {
        Some((min_x, min_y, max_x, max_y)) => {
            let crop_w = max_x - min_x + 1;
            let crop_h = max_y - min_y + 1;
            image::imageops::crop_imm(source, min_x, min_y, crop_w, crop_h).to_image()
        }
        None => source.clone(),
    };

    // Sisakan sedikit margin agar tidak terpotong di pojok taskbar.
    let target_inner = ((side_px as f32) * 0.92).round().max(1.0) as u32;
    let scale = (target_inner as f32 / cropped.width().max(1) as f32)
        .min(target_inner as f32 / cropped.height().max(1) as f32);
    let new_w = ((cropped.width() as f32) * scale).round().max(1.0) as u32;
    let new_h = ((cropped.height() as f32) * scale).round().max(1.0) as u32;

    let resized = image::imageops::resize(&cropped, new_w, new_h, FilterType::Lanczos3);

    let mut canvas = RgbaImage::from_pixel(side_px, side_px, Rgba([0, 0, 0, 0]));
    let offset_x = (side_px - new_w) / 2;
    let offset_y = (side_px - new_h) / 2;
    image::imageops::overlay(&mut canvas, &resized, offset_x as i64, offset_y as i64);
    canvas
}

fn load_rgba_pixels(bytes: &[u8], side_px: u32, label: &str, tight_fit: bool) -> (Vec<u8>, u32, u32) {
    let rgba_image = decode_rgba(bytes, label);

    let final_image = if tight_fit {
        fit_icon_to_canvas(&rgba_image, side_px)
    } else if rgba_image.width() == side_px && rgba_image.height() == side_px {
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
    let (pixels, width, height) = load_rgba_pixels(WINDOW_ICON_ICO, 256, "logo.ico", true);

    egui::IconData {
        rgba: pixels,
        width,
        height,
    }
}

/// Texture logo untuk ditampilkan di UI (panggil sekali saat `AppState::new`).
pub fn load_logo_texture(egui_ctx: &egui::Context) -> TextureHandle {
    let (pixels, width, height) = load_rgba_pixels(UI_LOGO_PNG, 256, "logo.png", false);

    let size = [width as usize, height as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, &pixels);

    egui_ctx.load_texture("redis_manager_logo", color_image, TextureOptions::LINEAR)
}
