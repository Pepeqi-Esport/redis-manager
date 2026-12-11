use crate::app::helpers::logo_helper;
use crate::app::states::autostart_state;
use crate::app::states::redis_state::{self, RedisPaths, RedisStatus};
use crate::app::states::runtime_bundle_state;
use crate::app::states::update_state::{UpdateCheckResult, UpdateInfo};
use crate::app::states::worker_state::{self, AppMessage, UiAction, WorkerMsg};
use crate::app::utils::locale::i18n;
use crate::app::utils::ui::theme;
use crate::config::app as app_config;
use crate::config::preferences::{
    load_language, load_theme_preference, save_language, save_theme_preference,
};
use eframe::egui::{self, TextureHandle};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub struct AppState {
    pub paths: Option<RedisPaths>,
    pub status: RedisStatus,
    pub busy: bool,
    pub autostart_enabled: bool,
    pub autostart_busy: bool,
    pub update_busy: bool,
    pub update_available: Option<UpdateInfo>,
    pub pending_quit: bool,
    pub theme_preference: theme::ThemePreference,
    pub language: i18n::Language,
    pub resolved_dark: bool,
    pub last_message: String,
    pub last_refresh: Instant,
    pub rx: Receiver<WorkerMsg>,
    pub action_tx: Sender<UiAction>,
    pub logo: TextureHandle,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::configure_style(&cc.egui_ctx);

        let theme_preference = load_theme_preference();
        let language = load_language();
        let resolved_dark = theme_preference.resolves_dark();

        theme::apply_theme(&cc.egui_ctx, theme_preference);

        cc.egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(
                logo_helper::load_window_icon(),
            ))));

        let logo = logo_helper::load_logo_texture(&cc.egui_ctx);

        let extract_error = runtime_bundle_state::ensure_extracted().err();
        let paths = RedisPaths::discover();
        let initial_status = paths
            .as_ref()
            .map(redis_state::status)
            .unwrap_or(RedisStatus::MissingInstall);

        let (tx, rx) = mpsc::channel();
        let (action_tx, action_rx) = mpsc::channel::<UiAction>();

        let worker_paths = paths.clone();
        thread::spawn(move || worker_state::worker_loop(worker_paths, action_rx, tx));

        let last_message = if let Some(err) = extract_error {
            i18n::Texts::with_error(&language.t().extract_failed, &err)
        } else {
            String::new()
        };

        let mut state = Self {
            paths,
            status: initial_status,
            busy: false,
            autostart_enabled: autostart_state::is_enabled(),
            autostart_busy: false,
            update_busy: false,
            update_available: None,
            pending_quit: false,
            theme_preference,
            language,
            resolved_dark,
            last_message,
            last_refresh: Instant::now(),
            rx,
            action_tx,
            logo,
        };
        state.request(UiAction::CheckUpdate { silent: true });
        state
    }

    pub fn t(&self) -> &'static i18n::Texts {
        self.language.t()
    }

    pub fn request(&mut self, action: UiAction) {
        let t = self.t();
        match &action {
            UiAction::Refresh => {
                let _ = self.action_tx.send(action);
            }
            UiAction::Start | UiAction::Stop => {
                if self.busy {
                    return;
                }
                self.busy = true;
                self.last_message = match action {
                    UiAction::Start => t.starting_redis.clone(),
                    UiAction::Stop => t.stopping_redis.clone(),
                    _ => self.last_message.clone(),
                };
                let _ = self.action_tx.send(action);
            }
            UiAction::SetAutostart(enabled) => {
                if self.autostart_busy {
                    return;
                }
                self.autostart_busy = true;
                if *enabled {
                    self.last_message = t.enabling_autostart.clone();
                } else {
                    self.last_message = t.disabling_autostart.clone();
                }
                let _ = self.action_tx.send(action);
            }
            UiAction::CheckUpdate { silent } => {
                if self.update_busy {
                    return;
                }
                self.update_busy = true;
                if !*silent {
                    self.last_message = t.checking_updates.clone();
                }
                let _ = self.action_tx.send(action);
            }
            UiAction::ApplyUpdate(_) => {
                if self.update_busy || self.update_available.is_none() {
                    return;
                }
                self.update_busy = true;
                self.last_message = t.downloading_update.clone();
                let _ = self.action_tx.send(action);
            }
        }
    }

    pub fn request_apply_update(&mut self) {
        if let Some(info) = self.update_available.clone() {
            self.request(UiAction::ApplyUpdate(info));
        }
    }

    pub fn poll_worker(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Status(status) => {
                    self.status = status;
                    self.last_refresh = Instant::now();
                }
                WorkerMsg::Done {
                    ok,
                    message,
                    status,
                } => {
                    self.busy = false;
                    self.status = status;
                    let rendered = self.render_message(&message);
                    if ok {
                        self.last_message = rendered;
                    } else {
                        self.last_message = self.t().error(&rendered);
                    }
                    self.last_refresh = Instant::now();
                }
                WorkerMsg::AutostartDone {
                    ok,
                    enabled,
                    message,
                } => {
                    self.autostart_busy = false;
                    let rendered = self.render_message(&message);
                    if ok {
                        self.autostart_enabled = enabled;
                        self.last_message = rendered;
                    } else {
                        self.last_message = self.t().error(&rendered);
                        self.autostart_enabled = autostart_state::is_enabled();
                    }
                }
                WorkerMsg::UpdateCheck { silent, result } => {
                    self.update_busy = false;
                    let t = self.t();
                    match result {
                        Ok(UpdateCheckResult::UpToDate { current }) => {
                            self.update_available = None;
                            if !silent {
                                self.last_message =
                                    i18n::Texts::with_version(&t.up_to_date, &current);
                            }
                        }
                        Ok(UpdateCheckResult::Available(info)) => {
                            let version = info.version.clone();
                            self.update_available.replace(info);
                            self.last_message =
                                i18n::Texts::with_version(&t.update_is_available, &version);
                        }
                        Err(message) => {
                            if !silent {
                                self.last_message = t.error(&message);
                            }
                        }
                    }
                }
                WorkerMsg::UpdateApply { ok, message, quit } => {
                    self.update_busy = false;
                    let rendered = self.render_message(&message);
                    if ok {
                        self.last_message = rendered;
                        self.pending_quit = quit;
                    } else {
                        self.last_message = self.t().error(&rendered);
                    }
                }
            }
        }
    }

    fn render_message(&self, message: &AppMessage) -> String {
        let t = self.t();
        match message {
            AppMessage::RedisStarted => t.redis_started.clone(),
            AppMessage::RedisStopped => t.redis_stopped.clone(),
            AppMessage::RuntimeNotFoundInstall => t.runtime_not_found_install.clone(),
            AppMessage::RuntimeNotFound => t.runtime_not_found_short.clone(),
            AppMessage::AutostartEnabled => t.autostart_enabled.clone(),
            AppMessage::AutostartEnabledRecreated => t.autostart_enabled_recreated.clone(),
            AppMessage::AutostartDisabled => t.autostart_disabled.clone(),
            AppMessage::AutostartAlreadyOff => t.autostart_already_off.clone(),
            AppMessage::UpdatingWillRestart { version } => {
                i18n::Texts::with_version(&t.updating_will_restart, version)
            }
            AppMessage::UpdatingViaInstaller { version } => {
                i18n::Texts::with_version(&t.updating_via_installer, version)
            }
            AppMessage::Detail(detail) => detail.clone(),
        }
    }

    pub fn palette(&self) -> theme::Palette {
        theme::Palette::for_dark(self.resolved_dark)
    }

    pub fn set_theme_preference(
        &mut self,
        ctx: &egui::Context,
        preference: theme::ThemePreference,
    ) {
        self.theme_preference = preference;
        self.resolved_dark = preference.resolves_dark();
        theme::apply_theme(ctx, preference);
        if let Err(err) = save_theme_preference(preference) {
            self.last_message = i18n::Texts::with_error(&self.t().save_theme_failed, &err);
        }
    }

    pub fn set_language(&mut self, language: i18n::Language) {
        self.language = language;
        if let Err(err) = save_language(language) {
            self.last_message = i18n::Texts::with_error(&self.t().save_language_failed, &err);
        }
    }

    pub fn sync_system_theme(&mut self, ctx: &egui::Context) {
        if self.theme_preference != theme::ThemePreference::System {
            return;
        }
        let dark = self.theme_preference.resolves_dark();
        if dark != self.resolved_dark {
            self.resolved_dark = dark;
            theme::apply_theme(ctx, self.theme_preference);
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        self.poll_worker();
        self.sync_system_theme(ctx);

        if self.pending_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.last_refresh.elapsed()
            >= Duration::from_millis(app_config::STATUS_REFRESH_INTERVAL_MS)
            && !self.busy
        {
            self.request(UiAction::Refresh);
            self.last_refresh = Instant::now();
        }

        ctx.request_repaint_after(Duration::from_millis(app_config::UI_REPAINT_INTERVAL_MS));
    }

    pub fn can_apply_update(&self) -> bool {
        self.update_available.is_some() && !self.update_busy
    }

    pub fn is_error_message(&self, message: &str) -> bool {
        let prefix = format!("{}:", self.t().error_prefix);
        message.starts_with(&prefix)
            || message.starts_with("Error:")
            || message.starts_with("Kesalahan:")
    }
}
