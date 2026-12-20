//! The actions both the tray menu and the window invoke, so their logic exists once.

use std::sync::{Mutex, PoisonError};

use f75_device::auto::Control;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;
use tauri_specta::Event;
use tracing::warn;

use crate::dto::{DeviceState, ModeDto};
use crate::error::AppError;
use crate::settings::{Settings, Store};
use crate::tray;
use crate::worker::Worker;

pub struct Core {
    pub worker: Worker,
    store: Store,
    settings: Mutex<Settings>,
}

impl Core {
    pub fn new(worker: Worker, store: Store, settings: Settings) -> Self {
        Self {
            worker,
            store,
            settings: Mutex::new(settings),
        }
    }

    fn update(
        &self,
        change: impl FnOnce(&mut Settings),
    ) -> Result<(Settings, DeviceState), AppError> {
        let mut guard = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = *guard;
        change(&mut next);
        self.store.save(next)?;
        *guard = next;
        Ok((next, self.worker.update_settings(next)))
    }
}

pub fn publish<R: Runtime>(app: &AppHandle<R>, state: &DeviceState) {
    if let Err(err) = state.clone().emit(app) {
        warn!(%err, "could not emit device state");
    }
    tray::show_state(app, state);
}

fn core<R: Runtime>(app: &AppHandle<R>) -> tauri::State<'_, Core> {
    app.state::<Core>()
}

pub fn set_target<R: Runtime>(app: &AppHandle<R>, mode: ModeDto) -> Result<DeviceState, AppError> {
    let core = core(app);
    let (_, state) = core.update(|s| s.target = mode)?;
    core.worker.send(Control::SetTarget(mode.into()))?;
    publish(app, &state);
    Ok(state)
}

pub fn set_auto<R: Runtime>(app: &AppHandle<R>, enabled: bool) -> Result<DeviceState, AppError> {
    let core = core(app);
    let (_, state) = core.update(|s| s.auto_enabled = enabled)?;
    core.worker.send(Control::SetEnabled(enabled))?;
    publish(app, &state);
    Ok(state)
}

/// The verified result arrives later as a `device://state` event.
pub fn switch_now<R: Runtime>(app: &AppHandle<R>, mode: ModeDto) -> Result<(), AppError> {
    core(app).worker.send(Control::ApplyNow(mode.into()))
}

pub fn refresh<R: Runtime>(app: &AppHandle<R>) -> Result<(), AppError> {
    core(app).worker.send(Control::Refresh)
}

pub fn autostart<R: Runtime>(app: &AppHandle<R>) -> Result<bool, AppError> {
    app.autolaunch().is_enabled().map_err(AppError::autostart)
}

pub fn set_autostart<R: Runtime>(app: &AppHandle<R>, enabled: bool) -> Result<bool, AppError> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(AppError::autostart)?;
    let now = autostart(app)?;
    tray::show_autostart(app, now);
    Ok(now)
}

pub fn show_settings<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(crate::window::LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
