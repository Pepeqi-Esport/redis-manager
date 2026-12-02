use crate::app::helpers::{load_texture, window_icon};
use crate::app::services::autostart_service;
use crate::app::services::redis_ctl_service::{self, RedisPaths, RedisStatus};
use crate::app::services::runtime_bundle_service;
use crate::app::services::update_service::UpdateInfo;
use crate::app::services::worker_service::{self, UiAction, WorkerMsg};
use crate::app::utils::{
    apply_theme, configure_style, Language, Texts, ThemePreference, STATUS_REFRESH_INTERVAL_MS,
    UI_REPAINT_INTERVAL_MS,
};
use crate::config::{load_language, load_theme_preference};
use crate::views::layouts::main_layout;
use eframe::egui::{self, TextureHandle};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub struct HomePage {
    pub paths: Option<RedisPaths>,
    pub status: RedisStatus,
    pub busy: bool,
    pub autostart_enabled: bool,
    pub autostart_busy: bool,
    pub update_busy: bool,
    pub update_available: Option<UpdateInfo>,
    pub pending_quit: bool,
    pub theme_preference: ThemePreference,
    pub language: Language,
    pub(crate) resolved_dark: bool,
    pub(crate) last_message: String,
    pub(crate) last_refresh: Instant,
    pub(crate) rx: Receiver<WorkerMsg>,
    pub(crate) action_tx: Sender<UiAction>,
    pub(crate) logo: TextureHandle,
}

impl HomePage {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);

        let theme_preference = load_theme_preference();
        let language = load_language();
        apply_theme(&cc.egui_ctx, theme_preference);
        let resolved_dark = theme_preference.resolves_dark();

        cc.egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(
                window_icon(),
            ))));

        let logo = load_texture(&cc.egui_ctx);

        let extract_error = runtime_bundle_service::ensure_extracted().err();
        let paths = RedisPaths::discover();
        let initial_status = paths
            .as_ref()
            .map(redis_ctl_service::status)
            .unwrap_or(RedisStatus::MissingInstall);

        let (tx, rx) = mpsc::channel();
        let (action_tx, action_rx) = mpsc::channel::<UiAction>();

        let worker_paths = paths.clone();
        thread::spawn(move || worker_service::worker_loop(worker_paths, action_rx, tx));

        let mut page = Self {
            paths,
            status: initial_status,
            busy: false,
            autostart_enabled: autostart_service::is_enabled(),
            autostart_busy: false,
            update_busy: false,
            update_available: None,
            pending_quit: false,
            theme_preference,
            language,
            resolved_dark,
            last_message: extract_error
                .map(|e| Texts::with_error(language.t().extract_failed, &e))
                .unwrap_or_default(),
            last_refresh: Instant::now(),
            rx,
            action_tx,
            logo,
        };
        page.request(UiAction::CheckUpdate { silent: true });
        page
    }
}

impl eframe::App for HomePage {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();
        self.sync_system_theme(ctx);

        if self.pending_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if self.last_refresh.elapsed() >= Duration::from_millis(STATUS_REFRESH_INTERVAL_MS)
            && !self.busy
        {
            self.request(UiAction::Refresh);
            self.last_refresh = Instant::now();
        }

        ctx.request_repaint_after(Duration::from_millis(UI_REPAINT_INTERVAL_MS));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        main_layout(ui, self);
    }
}
