//! Derive logo-256.png from assets/images/logo.ico, resize assets/images/logo.png
//! for the UI header, and embed assets/images/logo.ico as the Windows .exe icon.
//!
//! On the GNU toolchain, rustc's `--gc-sections` drops unreferenced
//! resource objects unless we force `--whole-archive`.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/images/logo.png");
    println!("cargo:rerun-if-changed=assets/images/logo.ico");
    // Rebuild when embedded Redis runtime files change.
    println!("cargo:rerun-if-changed=runtime/redis");
    embed_dotenv();

    if let Err(e) = generate_ui_logo() {
        panic!("failed to generate UI logo from assets/images/logo.png: {e}");
    }

    if let Err(e) = generate_logo_256_from_ico() {
        panic!("failed to generate logo-256.png from assets/images/logo.ico: {e}");
    }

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
            "API_UPDATE_URL" | "API_UPDATE_CODE" | "GITHUB_REPO_URL"
        ) {
            println!("cargo:rustc-env={key}={value}");
        }
    }
}

/// Resize `assets/images/logo.png` into `OUT_DIR/logo-ui-256.png` for the UI header.
fn generate_ui_logo() -> Result<(), Box<dyn std::error::Error>> {
    const SRC: &str = "assets/images/logo.png";
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let dst = out.join("logo-ui-256.png");

    let src = image::open(SRC)?.to_rgba8();
    let resized = image::imageops::resize(&src, 256, 256, image::imageops::FilterType::Lanczos3);
    resized.save(&dst)?;
    Ok(())
}

/// Extract the largest icon from `assets/images/logo.ico` into `assets/images/logo-256.png`.
fn generate_logo_256_from_ico() -> Result<(), Box<dyn std::error::Error>> {
    const SRC: &str = "assets/images/logo.ico";
    const DST: &str = "assets/images/logo-256.png";

    let file = std::fs::File::open(SRC)?;
    let icon_dir = ico::IconDir::read(file)?;
    let best_entry = icon_dir
        .entries()
        .iter()
        .max_by_key(|entry| entry.width() * entry.height())
        .ok_or("logo.ico has no icon entries")?;

    let decoded = best_entry.decode()?;
    let rgba = image::RgbaImage::from_raw(
        decoded.width(),
        decoded.height(),
        decoded.rgba_data().to_vec(),
    )
    .ok_or("failed to decode RGBA pixels from logo.ico")?;

    let final_image = if rgba.width() == 256 && rgba.height() == 256 {
        rgba
    } else {
        image::imageops::resize(&rgba, 256, 256, image::imageops::FilterType::Lanczos3)
    };
    final_image.save(DST)?;
    println!("cargo:rerun-if-changed={DST}");
    Ok(())
}

#[cfg(windows)]
fn embed_windows_icon() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let src_ico = manifest_dir.join("assets").join("images").join("logo.ico");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let ico_path = out.join("app_icon.ico");
    std::fs::copy(&src_ico, &ico_path)?;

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
