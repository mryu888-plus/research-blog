//! Lifecycle manager for an embedded `blog_site::preview::PreviewSession`.

use crate::models::PreviewStatus;
use anyhow::Result;
use blog_site::preview::{PreviewEvent, PreviewOptions, PreviewSession};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

#[derive(Default)]
struct SharedState {
    last_error: Option<String>,
    last_synced_ms: Option<u64>,
}

pub struct PreviewManager {
    session: Option<PreviewSession>,
    state: Arc<Mutex<SharedState>>,
}

impl Default for PreviewManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PreviewManager {
    pub fn new() -> Self {
        Self {
            session: None,
            state: Arc::new(Mutex::new(SharedState::default())),
        }
    }

    pub fn start(
        &mut self,
        root: &Path,
        mut on_event: impl FnMut(PreviewEvent) + Send + 'static,
    ) -> Result<PreviewStatus> {
        self.stop()?;
        let state = Arc::new(Mutex::new(SharedState {
            last_error: None,
            last_synced_ms: Some(now_ms()),
        }));
        let state_cb = state.clone();
        let session = PreviewSession::start(
            root,
            PreviewOptions {
                open_browser: false,
                install_ctrlc: false,
                inherit_stdio: false,
            },
            move |event| {
                if let Ok(mut guard) = state_cb.lock() {
                    match &event {
                        PreviewEvent::Synced { .. } | PreviewEvent::ZenUpdated => {
                            guard.last_error = None;
                            guard.last_synced_ms = Some(now_ms());
                        }
                        PreviewEvent::SyncError { message }
                        | PreviewEvent::ZenError { message }
                        | PreviewEvent::FigureError { message }
                        | PreviewEvent::ProfileError { message } => {
                            guard.last_error = Some(message.clone());
                        }
                        PreviewEvent::Exited {
                            unexpected: true,
                            code,
                        } => {
                            guard.last_error =
                                Some(format!("预览服务意外退出（错误码 {}）", code.unwrap_or(-1)));
                        }
                        _ => {}
                    }
                }
                on_event(event);
            },
        )?;
        self.state = state;
        self.session = Some(session);
        Ok(self.status())
    }

    pub fn stop(&mut self) -> Result<()> {
        if let Some(session) = self.session.take() {
            session.stop()?;
        }
        Ok(())
    }

    pub fn status(&self) -> PreviewStatus {
        let shared = self.state.lock().ok();
        match &self.session {
            Some(session) if session.is_running() => PreviewStatus {
                running: true,
                url: Some(session.url().to_string()),
                port: Some(session.port()),
                last_error: shared.as_ref().and_then(|s| s.last_error.clone()),
                last_synced_ms: shared.as_ref().and_then(|s| s.last_synced_ms),
            },
            _ => PreviewStatus {
                running: false,
                url: None,
                port: None,
                last_error: shared.as_ref().and_then(|s| s.last_error.clone()),
                last_synced_ms: shared.as_ref().and_then(|s| s.last_synced_ms),
            },
        }
    }
}

impl Drop for PreviewManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
