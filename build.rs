//! Embed a tightened copy of `assets/images/logo.ico` as the Windows .exe icon
//! and embed selected `.env` keys.
//!
//! On the GNU toolchain, rustc's `--gc-sections` drops unreferenced
//! resource objects unless we force `--whole-archive`.

#[cfg(windows)]
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/images/logo.png");
    println!("cargo:rerun-if-changed=assets/images/logo.ico");
    // Rebuild when embedded Redis runtime files change.
    println!("cargo:rerun-if-changed=runtime/redis");
    embed_dotenv();

    #[cfg(windows)]
    {
        if let Err(e) = embed_windows_icon() {
            panic!("failed to embed Windows app icon: {e}");
        }
    }
}

/// Embed selected `.env` keys as `env!("…")` for release binaries that ship without a `.env` file.
fn embed_dotenv() {
    println!("cargo:rerun-if-changed=.env");
    let Ok(contents) = std::fs::read_to_string(".env") else {
        return;
    };
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if matches!(
            key,
            "FIREBASE_PROJECT_ID"
                | "FIREBASE_APP_ID"
                | "FIREBASE_APP_KEY"
                | "FIREBASE_REMOTE_KEY"
                | "GITHUB_REPO_URL"
        ) {
            println!("cargo:rustc-env={key}={value}");
        }
    }
}

#[cfg(windows)]
fn embed_windows_icon() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let src_ico = manifest_dir.join("assets").join("images").join("logo.ico");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let ico_path = out.join("app_icon.ico");

    // Crop transparent padding so the taskbar / Explorer icon looks larger.
    write_tight_ico(&src_ico, &ico_path)?;

    let is_gnu = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    let mut res = winres::WindowsResource::new();
    if is_gnu {
        if let Some(bin) = mingw_bin_dir() {
            let windres = bin.join("windres.exe");
            let ar = bin.join("ar.exe");
            if windres.exists() {
                res.set_windres_path(windres.to_str().unwrap());
            }
            if ar.exists() {
                res.set_ar_path(ar.to_str().unwrap());
            }
        }
    }
    // windres is picky about separators in the generated .rc path.
    let icon_path = ico_path.to_string_lossy().replace('/', "\\");
    res.set_icon(&icon_path);

    // Stable copy for Inno Setup (installer/redis-manager.iss).
    let installer_ico = manifest_dir.join("installer").join("app.ico");
    if let Some(parent) = installer_ico.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(err) = std::fs::copy(&ico_path, &installer_ico) {
        println!("cargo:warning=failed to copy installer app.ico: {err}");
    }

    res.set("ProductName", "Redis Manager");
    res.set(
        "FileDescription",
        "Redis Manager - interactive local Redis control",
    );
    res.compile()?;

    // Force the resource archive into the final .exe (gnu + gc-sections only).
    // MSVC link.exe rejects -Wl flags (LNK1181).
    if is_gnu {
        let lib = out.join("libresource.a");
        println!("cargo:rustc-link-arg=-Wl,--whole-archive");
        println!("cargo:rustc-link-arg={}", lib.display());
        println!("cargo:rustc-link-arg=-Wl,--no-whole-archive");
    }
    Ok(())
}

#[cfg(windows)]
fn write_tight_ico(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let source = image::open(src)?.to_rgba8();
    let fitted = fit_icon_to_canvas(&source, 256);

    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16_u32, 24, 32, 48, 64, 128, 256] {
        let resized =
            image::imageops::resize(&fitted, size, size, image::imageops::FilterType::Lanczos3);
        let entry = ico::IconImage::from_rgba_data(size, size, resized.into_raw());
        dir.add_entry(ico::IconDirEntry::encode(&entry)?);
    }

    let mut file = std::fs::File::create(dst)?;
    dir.write(&mut file)?;
    Ok(())
}

#[cfg(windows)]
fn opaque_bounds(image: &image::RgbaImage, alpha_min: u8) -> Option<(u32, u32, u32, u32)> {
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

#[cfg(windows)]
fn fit_icon_to_canvas(source: &image::RgbaImage, side_px: u32) -> image::RgbaImage {
    let cropped = match opaque_bounds(source, 10) {
        Some((min_x, min_y, max_x, max_y)) => {
            let crop_w = max_x - min_x + 1;
            let crop_h = max_y - min_y + 1;
            image::imageops::crop_imm(source, min_x, min_y, crop_w, crop_h).to_image()
        }
        None => source.clone(),
    };

    let target_inner = ((side_px as f32) * 0.92).round().max(1.0) as u32;
    let scale = (target_inner as f32 / cropped.width().max(1) as f32)
        .min(target_inner as f32 / cropped.height().max(1) as f32);
    let new_w = ((cropped.width() as f32) * scale).round().max(1.0) as u32;
    let new_h = ((cropped.height() as f32) * scale).round().max(1.0) as u32;

    let resized = image::imageops::resize(
        &cropped,
        new_w,
        new_h,
        image::imageops::FilterType::Lanczos3,
    );

    let mut canvas = image::RgbaImage::from_pixel(side_px, side_px, image::Rgba([0, 0, 0, 0]));
    let offset_x = (side_px - new_w) / 2;
    let offset_y = (side_px - new_h) / 2;
    image::imageops::overlay(&mut canvas, &resized, offset_x as i64, offset_y as i64);
    canvas
}

#[cfg(windows)]
fn mingw_bin_dir() -> Option<PathBuf> {
    if let Ok(windres) = std::env::var("WINDRES") {
        return PathBuf::from(windres)
            .parent()
            .map(|p| p.to_path_buf());
    }
    let home = std::env::var("USERPROFILE").ok()?;
    let candidate = PathBuf::from(home)
        .join(".local")
        .join("mingw64")
        .join("bin");
    candidate.exists().then_some(candidate)
}
