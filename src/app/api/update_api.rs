//! Update info from Firebase Remote Config (see `.env`) and package download.

use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{copy, Write};
use std::path::Path;
use std::time::Duration;

const REMOTE_CONFIG_URL: &str = "https://firebaseremoteconfig.googleapis.com/v1/projects";

/// Remote Config requires an instance id. It only matters for percentage
/// rollouts, which we do not use, so every install sends the same value.
const APP_INSTANCE_ID: &str = "redis-manager-desktop";

#[derive(Deserialize)]
struct RemoteConfigResponse {
    /// `UPDATE` when parameters are returned, `NO_TEMPLATE` when nothing is published.
    #[serde(default)]
    state: String,
    /// The project is shared by several apps: one parameter per app, each holding a JSON string.
    entries: Option<HashMap<String, String>>,
}

/// JSON stored in the `FIREBASE_REMOTE_KEY` parameter. Other platforms' fields are ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct AppData {
    #[serde(default)]
    pub version: String,
    pub windows_x64_installer: Option<String>,
    pub windows_x64_portable: Option<String>,
}

/// Read a setting from the runtime environment, then from the value embedded at build time.
fn read_setting(key: &str, embedded: Option<&str>) -> Result<String, String> {
    if let Ok(value) = std::env::var(key) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    if let Some(value) = embedded {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    Err(format!("update check failed: {key} is not set"))
}

pub fn fetch_app_detail() -> Result<AppData, String> {
    let project_id = read_setting("FIREBASE_PROJECT_ID", option_env!("FIREBASE_PROJECT_ID"))?;
    let app_id = read_setting("FIREBASE_APP_ID", option_env!("FIREBASE_APP_ID"))?;
    let app_key = read_setting("FIREBASE_APP_KEY", option_env!("FIREBASE_APP_KEY"))?;
    let remote_key = read_setting("FIREBASE_REMOTE_KEY", option_env!("FIREBASE_REMOTE_KEY"))?;

    let url = format!("{REMOTE_CONFIG_URL}/{project_id}/namespaces/firebase:fetch");
    let payload = serde_json::json!({
        "appId": app_id,
        "appInstanceId": APP_INSTANCE_ID,
    });

    // Send the key as a header: ureq errors include the URL and are shown in the UI.
    let body = ureq::post(&url)
        .set("Content-Type", "application/json")
        .set("x-goog-api-key", &app_key)
        .timeout(Duration::from_secs(15))
        .send_string(&payload.to_string())
        .map_err(|e| format!("update check failed: {e}"))?
        .into_string()
        .map_err(|e| format!("update check failed: {e}"))?;

    parse_remote_config(&body, &remote_key)
}

fn parse_remote_config(body: &str, remote_key: &str) -> Result<AppData, String> {
    let response: RemoteConfigResponse =
        serde_json::from_str(body).map_err(|e| format!("invalid update response: {e}"))?;

    let Some(entries) = response.entries else {
        return Err(format!(
            "Remote Config has no published parameters (state: {})",
            response.state
        ));
    };
    let Some(value) = entries.get(remote_key) else {
        return Err(format!(
            "Remote Config parameter `{remote_key}` was not found"
        ));
    };
    let data: AppData = serde_json::from_str(value)
        .map_err(|e| format!("Remote Config parameter `{remote_key}` is not valid JSON: {e}"))?;
    if data.version.trim().is_empty() {
        return Err(format!(
            "`version` in Remote Config parameter `{remote_key}` is missing or empty"
        ));
    }
    Ok(data)
}

pub fn remote_file_available(url: &str) -> bool {
    let head = ureq::head(url).timeout(Duration::from_secs(10)).call();
    match head {
        Ok(resp) => (200..400).contains(&resp.status()),
        Err(ureq::Error::Status(code, _)) => (200..400).contains(&code),
        Err(_) => {
            // Some hosts reject HEAD; probe with a ranged GET instead.
            let ranged = ureq::get(url)
                .set("Range", "bytes=0-0")
                .timeout(Duration::from_secs(10))
                .call();
            match ranged {
                Ok(resp) => {
                    matches!(resp.status(), 200 | 206) || (200..400).contains(&resp.status())
                }
                Err(ureq::Error::Status(code, _)) => {
                    matches!(code, 200 | 206) || (200..400).contains(&code)
                }
                Err(_) => false,
            }
        }
    }
}

pub fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let response = ureq::get(url)
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|e| format!("download failed: {e}"))?;

    let mut reader = response.into_reader();
    let mut file =
        File::create(dest).map_err(|e| format!("failed to create {}: {e}", dest.display()))?;
    copy(&mut reader, &mut file).map_err(|e| format!("failed to write download: {e}"))?;
    file.flush()
        .map_err(|e| format!("failed to flush download: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_the_configured_key() {
        let body = r#"{
            "entries": {
                "redis_manager": "{\"version\":\"1.7.0\",\"windows_x64_installer\":\"\",\"windows_x64_portable\":\"https://example.com/portable.exe\",\"android_apk\":\"\"}",
                "s3_manager": "{\"version\":\"9.0.0\"}",
                "plain_text": "not json"
            },
            "state": "UPDATE",
            "templateVersion": "3"
        }"#;
        let data = parse_remote_config(body, "redis_manager").unwrap();
        assert_eq!(data.version, "1.7.0");
        assert_eq!(
            data.windows_x64_portable.as_deref(),
            Some("https://example.com/portable.exe")
        );
        assert_eq!(data.windows_x64_installer.as_deref(), Some(""));
    }

    #[test]
    fn unpublished_template_is_an_error() {
        let error =
            parse_remote_config(r#"{ "state": "NO_TEMPLATE" }"#, "redis_manager").unwrap_err();
        assert!(error.contains("NO_TEMPLATE"));
    }

    #[test]
    fn missing_key_is_an_error() {
        let body = r#"{ "entries": { "s3_manager": "{}" }, "state": "UPDATE" }"#;
        let error = parse_remote_config(body, "redis_manager").unwrap_err();
        assert!(error.contains("`redis_manager` was not found"));
    }

    #[test]
    fn invalid_json_value_is_an_error() {
        let body = r#"{ "entries": { "redis_manager": "1.7.0" }, "state": "UPDATE" }"#;
        let error = parse_remote_config(body, "redis_manager").unwrap_err();
        assert!(error.contains("not valid JSON"));
    }

    #[test]
    fn missing_version_is_an_error() {
        let body = r#"{ "entries": { "redis_manager": "{}" }, "state": "UPDATE" }"#;
        let error = parse_remote_config(body, "redis_manager").unwrap_err();
        assert!(error.contains("version"));
    }

    /// Calls the real Firebase project:
    /// `cargo test live_remote_config -- --ignored --nocapture`
    #[test]
    #[ignore = "needs network access"]
    fn live_remote_config() {
        println!("{:?}", fetch_app_detail().unwrap());
    }
}
