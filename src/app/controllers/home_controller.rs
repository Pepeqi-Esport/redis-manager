use crate::app::services::autostart_service;
use crate::app::services::update_service::UpdateCheckResult;
use crate::app::services::worker_service::{AppMessage, UiAction, WorkerMsg};
use crate::app::utils::{apply_theme, Language, Palette, Texts, ThemePreference};
use crate::config::{save_language, save_theme_preference};
use crate::views::pages::HomePage;
use eframe::egui;
use std::time::Instant;

impl HomePage {
    pub fn t(&self) -> Texts {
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
                    UiAction::Start => t.starting_redis.into(),
                    UiAction::Stop => t.stopping_redis.into(),
                    _ => self.last_message.clone(),
                };
                let _ = self.action_tx.send(action);
            }
            UiAction::SetAutostart(enabled) => {
                if self.autostart_busy {
                    return;
                }
                self.autostart_busy = true;
                self.last_message = if *enabled {
                    t.enabling_autostart.into()
                } else {
                    t.disabling_autostart.into()
                };
                let _ = self.action_tx.send(action);
            }
            UiAction::CheckUpdate { silent } => {
                if self.update_busy {
                    return;
                }
                self.update_busy = true;
                if !*silent {
                    self.last_message = t.checking_updates.into();
                }
                let _ = self.action_tx.send(action);
            }
            UiAction::ApplyUpdate(_) => {
                if self.update_busy || self.update_available.is_none() {
                    return;
                }
                self.update_busy = true;
                self.last_message = t.downloading_update.into();
                let _ = self.action_tx.send(action);
            }
        }
    }

    pub fn request_apply_update(&mut self) {
        if let Some(info) = self.update_available.clone() {
            self.request(UiAction::ApplyUpdate(info));
        }
    }

    pub(crate) fn poll_worker(&mut self) {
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
                    self.last_message = if ok {
                        rendered
                    } else {
                        self.t().error(&rendered)
                    };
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
                        self.autostart_enabled = autostart_service::is_enabled();
                    }
                }
                WorkerMsg::UpdateCheck { silent, result } => {
                    self.update_busy = false;
                    let t = self.t();
                    match result {
                        Ok(UpdateCheckResult::UpToDate { current }) => {
                            self.update_available = None;
                            if !silent {
                                self.last_message = Texts::with_version(t.up_to_date, &current);
                            }
                        }
                        Ok(UpdateCheckResult::Available(info)) => {
                            let version = info.version.clone();
                            self.update_available = Some(info);
                            self.last_message =
                                Texts::with_version(t.update_is_available, &version);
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
            AppMessage::RedisStarted => t.redis_started.to_string(),
            AppMessage::RedisStopped => t.redis_stopped.to_string(),
            AppMessage::RuntimeNotFoundInstall => t.runtime_not_found_install.to_string(),
            AppMessage::RuntimeNotFound => t.runtime_not_found_short.to_string(),
            AppMessage::AutostartEnabled => t.autostart_enabled.to_string(),
            AppMessage::AutostartEnabledRecreated => t.autostart_enabled_recreated.to_string(),
            AppMessage::AutostartDisabled => t.autostart_disabled.to_string(),
            AppMessage::AutostartAlreadyOff => t.autostart_already_off.to_string(),
            AppMessage::UpdatingWillRestart { version } => {
                Texts::with_version(t.updating_will_restart, version)
            }
            AppMessage::UpdatingViaInstaller { version } => {
                Texts::with_version(t.updating_via_installer, version)
            }
            AppMessage::Detail(detail) => detail.clone(),
        }
    }

    pub fn palette(&self) -> Palette {
        Palette::for_dark(self.resolved_dark)
    }

    pub fn set_theme_preference(&mut self, ctx: &egui::Context, preference: ThemePreference) {
        self.theme_preference = preference;
        self.resolved_dark = preference.resolves_dark();
        apply_theme(ctx, preference);
        if let Err(err) = save_theme_preference(preference) {
            self.last_message = Texts::with_error(self.t().save_theme_failed, &err);
        }
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language;
        if let Err(err) = save_language(language) {
            self.last_message = Texts::with_error(self.t().save_language_failed, &err);
        }
    }

    pub(crate) fn sync_system_theme(&mut self, ctx: &egui::Context) {
        if self.theme_preference != ThemePreference::System {
            return;
        }
        let dark = self.theme_preference.resolves_dark();
        if dark != self.resolved_dark {
            self.resolved_dark = dark;
            apply_theme(ctx, self.theme_preference);
        }
    }

    pub fn can_apply_update(&self) -> bool {
        self.update_available.is_some() && !self.update_busy
    }

    pub fn is_error_message(&self, message: &str) -> bool {
        let prefix = format!("{}:", self.t().error_prefix);
        message.starts_with(&prefix) || message.starts_with("Error:") || message.starts_with("Kesalahan:")
    }
}
