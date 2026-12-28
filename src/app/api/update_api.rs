//! Update info from Firebase Remote Config (see `.env`) and package download.

use serde::Deserialize;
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
    entries: Option<AppData>,
}

/// Remote Config parameters. The field names are the parameter keys in Firebase.
#[derive(Debug, Clone, Deserialize)]
pub struct AppData {
    #[serde(default)]
    pub version: String,
    pub installer_x64_file_url: Option<String>,
    pub portable_x64_file_url: Option<String>,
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

    parse_remote_config(&body)
}

fn parse_remote_config(body: &str) -> Result<AppData, String> {
    let response: RemoteConfigResponse =
        serde_json::from_str(body).map_err(|e| format!("invalid update response: {e}"))?;

    let Some(data) = response.entries else {
        return Err(format!(
            "Remote Config has no published parameters (state: {})",
            response.state
        ));
    };
    if data.version.trim().is_empty() {
        return Err("Remote Config parameter `version` is missing or empty".to_string());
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
    fn parses_published_parameters() {
        let body = r#"{
            "entries": {
                "version": "1.7.0",
                "portable_x64_file_url": "https://example.com/portable.exe",
                "unrelated_parameter": "ignored"
            },
            "state": "UPDATE",
            "templateVersion": "3"
        }"#;
        let data = parse_remote_config(body).unwrap();
        assert_eq!(data.version, "1.7.0");
        assert_eq!(
            data.portable_x64_file_url.as_deref(),
            Some("https://example.com/portable.exe")
        );
        assert!(data.installer_x64_file_url.is_none());
    }

    #[test]
    fn unpublished_template_is_an_error() {
        let error = parse_remote_config(r#"{ "state": "NO_TEMPLATE" }"#).unwrap_err();
        assert!(error.contains("NO_TEMPLATE"));
    }

    #[test]
    fn missing_version_is_an_error() {
        let body = r#"{ "entries": { "other": "value" }, "state": "UPDATE" }"#;
        let error = parse_remote_config(body).unwrap_err();
        assert!(error.contains("version"));
    }

    /// Calls the real Firebase project:
    /// `cargo test live_remote_config -- --ignored --nocapture`
    #[test]
    #[ignore = "needs network access"]
    fn live_remote_config() {
        println!("{:?}", fetch_app_detail());
    }
}
