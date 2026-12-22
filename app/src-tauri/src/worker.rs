//! Owns the device thread and the latest known state; everything else talks to it.

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use f75_device::auto::{self, AutoConfig, Control, Status};
use f75_device::hotplug::{self, HotplugEvent, Watcher};
use f75_device::mode::Outcome;
use tracing::{info, warn};

use crate::dto::{DeviceState, ModeDto, Problem};
use crate::error::AppError;
use crate::settings::Settings;

pub struct Worker {
    tx: Sender<Control>,
    state: Arc<Mutex<DeviceState>>,
    _watcher: Option<Watcher>,
}

impl Worker {
    /// `on_change` runs on the device thread after every state change; `on_arrival` on
    /// the hotplug thread whenever a link of the keyboard appears.
    pub fn start(
        settings: Settings,
        on_change: impl Fn(&DeviceState) + Send + 'static,
        on_arrival: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(DeviceState {
            link: None,
            mode: None,
            target: settings.target,
            auto_enabled: settings.auto_enabled,
            problem: None,
        }));

        let hotplug_tx = tx.clone();
        let watcher = hotplug::watch(move |event| {
            if matches!(event, HotplugEvent::Arrived(_)) {
                on_arrival();
            }
            let _ = hotplug_tx.send(Control::Device(event));
        })
        .inspect_err(|err| warn!(%err, "hotplug unavailable; only manual refresh will work"))
        .ok();

        let mut config = AutoConfig::for_target(settings.target.into());
        config.enabled = settings.auto_enabled;
        let shared = Arc::clone(&state);
        thread::Builder::new()
            .name("f75-device".into())
            .spawn(move || {
                auto::run(config, &rx, |status| {
                    let snapshot = {
                        let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
                        apply_status(&mut s, &status);
                        s.clone()
                    };
                    on_change(&snapshot);
                });
                info!("device worker stopped");
            })
            .inspect_err(|err| warn!(%err, "could not start device worker"))
            .ok();

        Self {
            tx,
            state,
            _watcher: watcher,
        }
    }

    pub fn state(&self) -> DeviceState {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn send(&self, control: Control) -> Result<(), AppError> {
        self.tx
            .send(control)
            .map_err(|_| AppError::worker_stopped())
    }

    /// Updates the cached settings fields immediately so the UI does not lag the request.
    pub fn update_settings(&self, settings: Settings) -> DeviceState {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.target = settings.target;
        s.auto_enabled = settings.auto_enabled;
        s.clone()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.tx.send(Control::Shutdown);
    }
}

fn apply_status(state: &mut DeviceState, status: &Status) {
    match status {
        Status::Applied { link, outcome } => {
            state.link = Some((*link).into());
            state.mode = Some(match *outcome {
                Outcome::AlreadySet(m) | Outcome::Changed { to: m, .. } => m.into(),
                Outcome::WouldChange { from, .. } => from.into(),
            });
            state.problem = None;
        }
        Status::Observed { link, mode } => {
            state.link = Some((*link).into());
            state.mode = mode.map(ModeDto::from);
            state.problem = None;
        }
        Status::Retrying { link, .. } => {
            state.link = Some((*link).into());
            state.problem = Some(Problem::NotAnswering);
        }
        Status::GaveUp { .. } | Status::Unreachable(_) => {
            state.problem = Some(Problem::Unreachable);
        }
        Status::Disconnected(link) => {
            if state.link == Some((*link).into()) {
                state.link = None;
                state.mode = None;
                state.problem = None;
            }
        }
    }
}
