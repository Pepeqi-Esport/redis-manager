use std::path::{Path, PathBuf};

pub fn exe_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "failed to resolve executable directory".to_string())
}

pub fn is_setup_install() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let normalized = path_for_windows(&normalize_path(&exe)).to_ascii_lowercase();
    if normalized.contains(r"\program files\") || normalized.contains(r"\program files (x86)\") {
        return true;
    }
    exe_dir()
        .map(|dir| dir.join("unins000.exe").is_file())
        .unwrap_or(false)
}

fn exe_dir_or_cwd() -> PathBuf {
    exe_dir().unwrap_or_else(|_| {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    })
}

pub fn path_beside_exe(relative: impl AsRef<Path>) -> Result<PathBuf, String> {
    Ok(exe_dir()?.join(relative))
}

/// `%LOCALAPPDATA%\Redis Manager` (falls back beside the exe if the env var is missing).
pub fn app_data_dir() -> PathBuf {
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(base).join("Redis Manager");
    }
    exe_dir_or_cwd()
}

fn legacy_app_data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("RedisManager"))
}

pub fn ensure_app_data_dir() -> Result<PathBuf, String> {
    let dir = app_data_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create app data dir {}: {e}", dir.display()))?;
    Ok(dir)
}

pub fn config_json_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn redis_data_dir() -> Result<PathBuf, String> {
    Ok(app_data_dir().join("data"))
}

pub fn ensure_redis_data_dir() -> Result<PathBuf, String> {
    let dir = redis_data_dir()?;
    if !dir.exists() {
        if let Some(legacy_dir) = legacy_app_data_dir() {
            let old_data = legacy_dir.join("data");
            if old_data.is_dir() {
                let _ = std::fs::rename(&old_data, &dir);
            }
        }
    }
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create Redis data dir {}: {e}", dir.display()))?;
    Ok(dir)
}

pub fn ensure_sidecar_config_files() {
    let _ = ensure_app_data_dir();
    let config = config_json_path();
    if !config.is_file() {
        if let Some(legacy_dir) = legacy_app_data_dir() {
            let legacy_config = legacy_dir.join("config.json");
            if legacy_config.is_file() {
                if std::fs::copy(&legacy_config, &config).is_ok() {
                    let _ = std::fs::remove_file(&legacy_config);
                }
            }
        }
    }
    if !config.is_file() {
        let old = exe_dir_or_cwd().join("config.json");
        if old.is_file() && old != config {
            if std::fs::copy(&old, &config).is_ok() {
                let _ = std::fs::remove_file(&old);
            }
        }
    }
    if !config.is_file() {
        let _ = std::fs::write(
            &config,
            "{\n  \"theme\": \"system\",\n  \"language\": \"en\"\n}\n",
        );
    }
    let _ = ensure_redis_data_dir();
}

pub fn normalize_path(path: &Path) -> PathBuf {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
}

pub fn path_for_windows(path: &Path) -> String {
    let mut s = path.display().to_string().replace('/', "\\");
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        s = stripped.to_string();
    }
    s
}

pub fn path_to_cygwin(path: &Path) -> Result<String, String> {
    let windows = path_for_windows(&normalize_path(path));
    let windows = windows.trim_end_matches(['\\', '/']);

    let Some((drive, rest)) = windows.split_once(':') else {
        return Ok(windows.replace('\\', "/"));
    };

    let drive = drive
        .chars()
        .next()
        .ok_or_else(|| format!("invalid Windows path: {windows}"))?
        .to_ascii_lowercase();

    if !drive.is_ascii_alphabetic() {
        return Err(format!("invalid Windows drive in path: {windows}"));
    }

    let rest = rest.replace('\\', "/");
    Ok(format!("/cygdrive/{drive}{rest}"))
}
