//! Paths next to the running executable (portable install layout).

use std::path::{Path, PathBuf};

/// Directory that contains the running executable.
pub fn exe_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "failed to resolve executable directory".to_string())
}

/// True when this build was installed by the setup (Inno), not a portable copy.
///
/// Detects Program Files installs and the presence of Inno's `unins000.exe`.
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

/// Path next to the executable (`exe_dir/relative`).
pub fn path_beside_exe(relative: impl AsRef<Path>) -> Result<PathBuf, String> {
    Ok(exe_dir()?.join(relative))
}

pub fn config_json_path() -> PathBuf {
    exe_dir_or_cwd().join("config.json")
}

/// Writable Redis persistence directory.
///
/// Installer layouts live under Program Files (often read-only for users), so RDB/AOF
/// must not use `runtime/redis` (`dir ./`). Prefer `%LOCALAPPDATA%\RedisManager\data`.
pub fn redis_data_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "LOCALAPPDATA is not set".to_string())?;
    Ok(base.join("RedisManager").join("data"))
}

/// Ensure the Redis data directory exists and is usable for RDB snapshots.
pub fn ensure_redis_data_dir() -> Result<PathBuf, String> {
    let dir = redis_data_dir()?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create Redis data dir {}: {e}", dir.display()))?;
    Ok(dir)
}

/// Create required sidecar files beside the exe if they are missing (`config.json`).
/// Safe to call on every launch.
pub fn ensure_sidecar_config_files() {
    let config = config_json_path();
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
    // canonicalize() on Windows may prefix \\?\ which can break Run entries.
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        s = stripped.to_string();
    }
    s
}

/// Convert a Windows path to a Cygwin-style path for the bundled redis-server.
///
/// Example: `C:\Users\a\AppData\Local\RedisManager\data`
///       -> `/cygdrive/c/Users/a/AppData/Local/RedisManager/data`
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
