use crate::app::services::autostart_service::{self, DisableOutcome, EnableOutcome};
use crate::app::services::redis_ctl_service::{self, RedisPaths, RedisStatus};
use crate::app::services::update_service::{self, UpdateCheckResult, UpdateInfo, UpdateKind};
use std::sync::mpsc::{Receiver, Sender};

pub enum UiAction {
    Start,
    Stop,
    Refresh,
    SetAutostart(bool),
    CheckUpdate { silent: bool },
    ApplyUpdate(UpdateInfo),
}

#[derive(Debug, Clone)]
pub enum AppMessage {
    RedisStarted,
    RedisStopped,
    RuntimeNotFoundInstall,
    RuntimeNotFound,
    AutostartEnabled,
    AutostartEnabledRecreated,
    AutostartDisabled,
    AutostartAlreadyOff,
    UpdatingWillRestart { version: String },
    UpdatingViaInstaller { version: String },
    Detail(String),
}

pub enum WorkerMsg {
    Status(RedisStatus),
    Done {
        ok: bool,
        message: AppMessage,
        status: RedisStatus,
    },
    AutostartDone {
        ok: bool,
        enabled: bool,
        message: AppMessage,
    },
    UpdateCheck {
        silent: bool,
        result: Result<UpdateCheckResult, String>,
    },
    UpdateApply {
        ok: bool,
        message: AppMessage,
        quit: bool,
    },
}

pub fn worker_loop(
    paths: Option<RedisPaths>,
    actions: Receiver<UiAction>,
    out: Sender<WorkerMsg>,
) {
    while let Ok(action) = actions.recv() {
        match action {
            UiAction::Refresh => {
                let status = paths
                    .as_ref()
                    .map(redis_ctl_service::status)
                    .unwrap_or(RedisStatus::MissingInstall);
                let _ = out.send(WorkerMsg::Status(status));
            }
            UiAction::Start => {
                let Some(paths) = paths.as_ref() else {
                    let _ = out.send(WorkerMsg::Done {
                        ok: false,
                        message: AppMessage::RuntimeNotFoundInstall,
                        status: RedisStatus::MissingInstall,
                    });
                    continue;
                };
                let result = redis_ctl_service::start(paths);
                let status = redis_ctl_service::status(paths);
                let _ = out.send(match result {
                    Ok(()) => WorkerMsg::Done {
                        ok: true,
                        message: AppMessage::RedisStarted,
                        status,
                    },
                    Err(message) => WorkerMsg::Done {
                        ok: false,
                        message: AppMessage::Detail(message),
                        status,
                    },
                });
            }
            UiAction::Stop => {
                let Some(paths) = paths.as_ref() else {
                    let _ = out.send(WorkerMsg::Done {
                        ok: false,
                        message: AppMessage::RuntimeNotFoundInstall,
                        status: RedisStatus::MissingInstall,
                    });
                    continue;
                };
                let result = redis_ctl_service::stop(paths);
                let status = redis_ctl_service::status(paths);
                let _ = out.send(match result {
                    Ok(()) => WorkerMsg::Done {
                        ok: true,
                        message: AppMessage::RedisStopped,
                        status,
                    },
                    Err(message) => WorkerMsg::Done {
                        ok: false,
                        message: AppMessage::Detail(message),
                        status,
                    },
                });
            }
            UiAction::SetAutostart(enabled) => {
                let result: Result<(bool, AppMessage), AppMessage> = if enabled {
                    match paths.as_ref() {
                        Some(paths) => autostart_service::enable(paths)
                            .map(|outcome| {
                                (
                                    true,
                                    match outcome {
                                        EnableOutcome::Created => AppMessage::AutostartEnabled,
                                        EnableOutcome::Recreated => {
                                            AppMessage::AutostartEnabledRecreated
                                        }
                                    },
                                )
                            })
                            .map_err(AppMessage::Detail),
                        None => Err(AppMessage::RuntimeNotFound),
                    }
                } else {
                    autostart_service::disable(paths.as_ref())
                        .map(|outcome| {
                            (
                                false,
                                match outcome {
                                    DisableOutcome::Removed => AppMessage::AutostartDisabled,
                                    DisableOutcome::AlreadyAbsent => {
                                        AppMessage::AutostartAlreadyOff
                                    }
                                },
                            )
                        })
                        .map_err(AppMessage::Detail)
                };

                let _ = out.send(match result {
                    Ok((enabled, message)) => WorkerMsg::AutostartDone {
                        ok: true,
                        enabled,
                        message,
                    },
                    Err(message) => WorkerMsg::AutostartDone {
                        ok: false,
                        enabled: autostart_service::is_enabled(),
                        message,
                    },
                });
            }
            UiAction::CheckUpdate { silent } => {
                let result = update_service::check_for_update();
                let _ = out.send(WorkerMsg::UpdateCheck { silent, result });
            }
            UiAction::ApplyUpdate(info) => {
                // Best-effort stop so redis-server.exe isn't locking files during replace.
                if let Some(paths) = paths.as_ref() {
                    let _ = redis_ctl_service::stop(paths);
                }
                let version = info.version.clone();
                let kind = info.kind;
                let result = update_service::apply_update(&info);
                let _ = out.send(match result {
                    Ok(()) => WorkerMsg::UpdateApply {
                        ok: true,
                        message: match kind {
                            UpdateKind::Installer => AppMessage::UpdatingViaInstaller { version },
                            UpdateKind::Portable => AppMessage::UpdatingWillRestart { version },
                        },
                        quit: true,
                    },
                    Err(message) => WorkerMsg::UpdateApply {
                        ok: false,
                        message: AppMessage::Detail(message),
                        quit: false,
                    },
                });
            }
        }
    }
}
