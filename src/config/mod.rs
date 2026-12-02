use crate::app::helpers::config_json_path;
use crate::app::utils::{Language, ThemePreference};

#[derive(Debug, Clone, Copy)]
pub struct AppConfig {
    pub theme: ThemePreference,
    pub language: Language,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            language: Language::English,
        }
    }
}

pub fn load_config() -> AppConfig {
    let path = config_json_path();
    let Ok(contents) = std::fs::read_to_string(&path) else {
        let defaults = AppConfig::default();
        let _ = save_config(defaults);
        return defaults;
    };
    parse_config_json(&contents).unwrap_or_default()
}

pub fn load_theme_preference() -> ThemePreference {
    load_config().theme
}

pub fn load_language() -> Language {
    load_config().language
}

pub fn save_theme_preference(preference: ThemePreference) -> Result<(), String> {
    let mut config = load_config();
    config.theme = preference;
    save_config(config)
}

pub fn save_language(language: Language) -> Result<(), String> {
    let mut config = load_config();
    config.language = language;
    save_config(config)
}

pub fn save_config(config: AppConfig) -> Result<(), String> {
    let path = config_json_path();
    let body = format!(
        "{{\n  \"theme\": \"{}\",\n  \"language\": \"{}\"\n}}\n",
        config.theme.as_str(),
        config.language.as_str()
    );
    std::fs::write(path, body).map_err(|e| e.to_string())
}

fn parse_config_json(contents: &str) -> Option<AppConfig> {
    let compact: String = contents.chars().filter(|c| !c.is_whitespace()).collect();
    let theme = json_string_value(&compact, "theme")
        .and_then(ThemePreference::parse)
        .unwrap_or(ThemePreference::System);
    let language = json_string_value(&compact, "language")
        .and_then(Language::parse)
        .unwrap_or(Language::English);
    Some(AppConfig { theme, language })
}

fn json_string_value<'a>(compact: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\":\"");
    let start = compact.find(&needle)? + needle.len();
    let end = compact[start..].find('"')? + start;
    Some(&compact[start..end])
}
