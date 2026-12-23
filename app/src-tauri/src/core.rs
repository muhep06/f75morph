//! The actions both the tray menu and the window invoke, so their logic exists once.

use std::sync::{Mutex, PoisonError};

use f75_device::auto::Control;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;
use tauri_specta::Event;
use tracing::warn;

use crate::dto::{DeviceState, KeyMappingDto, ModeDto};
use crate::error::AppError;
use crate::remapper::Remapper;
use crate::settings::{Settings, Store};
use crate::tray;
use crate::worker::Worker;

pub struct Core {
    pub worker: Worker,
    /// `None` where the system cannot remap keys.
    remapper: Option<Remapper>,
    store: Store,
    settings: Mutex<Settings>,
}

impl Core {
    pub fn new(
        worker: Worker,
        remapper: Option<Remapper>,
        store: Store,
        settings: Settings,
    ) -> Self {
        Self {
            worker,
            remapper,
            store,
            settings: Mutex::new(settings),
        }
    }

    fn settings(&self) -> Settings {
        *self.settings.lock().unwrap_or_else(PoisonError::into_inner)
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

/// `None` where the system cannot remap keys; the window then hides the card.
pub fn key_mapping<R: Runtime>(app: &AppHandle<R>) -> Option<KeyMappingDto> {
    let core = core(app);
    core.remapper.as_ref().map(|_| core.settings().key_mapping)
}

/// Applied first and saved only if the keyboard took it.
pub fn set_key_mapping<R: Runtime>(
    app: &AppHandle<R>,
    next: KeyMappingDto,
) -> Result<KeyMappingDto, AppError> {
    let core = core(app);
    let remapper = core
        .remapper
        .as_ref()
        .ok_or_else(|| AppError::key_mapping("not supported on this system"))?;
    let mapping = next.mapping().map_err(AppError::key_mapping)?;
    remapper.set(mapping).map_err(AppError::key_mapping)?;
    core.update(|s| s.key_mapping = next)?;
    Ok(next)
}

/// Leaves the keyboard as it was before the app started.
pub fn on_exit<R: Runtime>(app: &AppHandle<R>) {
    let Some(core) = app.try_state::<Core>() else {
        return;
    };
    let cleared = core.remapper.as_ref().map(|r| r.set(None));
    if let Some(Err(err)) = cleared {
        warn!(%err, "could not clear the key mapping");
    }
}

pub fn show_settings<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(crate::window::LABEL) {
        #[cfg(target_os = "macos")]
        crate::popover::show(&window);
        #[cfg(not(target_os = "macos"))]
        {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}
