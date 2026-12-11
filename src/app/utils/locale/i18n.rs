use serde::Deserialize;
use std::sync::OnceLock;

const EN_JSON: &str = include_str!("../../../locale/en.json");
const ID_JSON: &str = include_str!("../../../locale/id.json");

static EN_TEXTS: OnceLock<Texts> = OnceLock::new();
static ID_TEXTS: OnceLock<Texts> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Indonesian,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Indonesian];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Indonesian => "id",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Some(Self::English),
            "id" | "in" | "indonesia" | "indonesian" | "bahasa" => Some(Self::Indonesian),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Indonesian => "Indonesia",
        }
    }

    pub fn t(self) -> &'static Texts {
        match self {
            Self::English => EN_TEXTS.get_or_init(|| {
                serde_json::from_str(EN_JSON).expect("failed to parse src/locale/en.json")
            }),
            Self::Indonesian => ID_TEXTS.get_or_init(|| {
                serde_json::from_str(ID_JSON).expect("failed to parse src/locale/id.json")
            }),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Texts {
    pub app_subtitle: String,
    pub running: String,
    pub stopped: String,
    pub incomplete: String,
    pub ready: String,
    pub error_prefix: String,

    pub metric: String,
    pub redis: String,
    pub host: String,
    pub port: String,
    pub on: String,
    pub off: String,
    pub runtime_missing_title: String,
    pub runtime_missing_body: String,

    pub settings: String,
    pub redis_service: String,
    pub launch_on_startup: String,
    pub theme_system: String,
    pub theme_light: String,
    pub theme_dark: String,
    pub startup_hint: String,
    pub check_for_updates: String,
    pub checking_for_updates: String,

    pub update_available: String,
    pub update_ready_body: String,
    pub update: String,
    pub updating: String,

    pub starting_redis: String,
    pub stopping_redis: String,
    pub enabling_autostart: String,
    pub disabling_autostart: String,
    pub checking_updates: String,
    pub downloading_update: String,
    pub redis_started: String,
    pub redis_stopped: String,
    pub runtime_not_found_install: String,
    pub runtime_not_found_short: String,
    pub autostart_enabled: String,
    pub autostart_enabled_recreated: String,
    pub autostart_disabled: String,
    pub autostart_already_off: String,
    pub up_to_date: String,
    pub update_is_available: String,
    pub updating_will_restart: String,
    pub updating_via_installer: String,
    pub extract_failed: String,
    pub save_theme_failed: String,
    pub save_language_failed: String,
}

impl Texts {
    pub fn with_version(template: &str, version: &str) -> String {
        template.replace("{version}", version)
    }

    pub fn with_error(template: &str, error: &str) -> String {
        template.replace("{error}", error)
    }

    pub fn error(&self, detail: &str) -> String {
        format!("{}: {detail}", self.error_prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_json_files_parse_cleanly() {
        let en = Language::English.t();
        let id = Language::Indonesian.t();
        assert_eq!(en.metric, "Metric");
        assert_eq!(id.metric, "Metrik");
    }
}
