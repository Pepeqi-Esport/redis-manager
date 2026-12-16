use crate::app::helpers::path_helper;
use crate::app::utils::locale::i18n;
use crate::app::utils::ui::theme;

#[derive(Debug, Clone, Copy)]
pub struct AppConfig {
    pub theme: theme::ThemePreference,
    pub language: i18n::Language,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: theme::ThemePreference::System,
            language: i18n::Language::English,
        }
    }
}

pub fn load_config() -> AppConfig {
    let path = path_helper::config_json_path();
    let Ok(contents) = std::fs::read_to_string(&path) else {
        let defaults = AppConfig::default();
        let _ = save_config(defaults);
        return defaults;
    };
    parse_config_json(&contents).unwrap_or_default()
}

pub fn load_theme_preference() -> theme::ThemePreference {
    load_config().theme
}

pub fn load_language() -> i18n::Language {
    load_config().language
}

pub fn save_theme_preference(preference: theme::ThemePreference) -> Result<(), String> {
    let mut config = load_config();
    config.theme = preference;
    save_config(config)
}

pub fn save_language(language: i18n::Language) -> Result<(), String> {
    let mut config = load_config();
    config.language = language;
    save_config(config)
}

pub fn save_config(config: AppConfig) -> Result<(), String> {
    path_helper::ensure_app_data_dir()?;
    let path = path_helper::config_json_path();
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
        .and_then(theme::ThemePreference::parse)
        .unwrap_or(theme::ThemePreference::System);
    let language = json_string_value(&compact, "language")
        .and_then(i18n::Language::parse)
        .unwrap_or(i18n::Language::English);
    Some(AppConfig { theme, language })
}

fn json_string_value<'a>(compact: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\":\"");
    let start = compact.find(&needle)? + needle.len();
    let end = compact[start..].find('"')? + start;
    Some(&compact[start..end])
}
