//! Looks for a newer release on GitHub and installs it when asked. The plugin checks the
//! update's signature against the public key in tauri.conf.json before installing.
//!
//! An update the app downloads itself carries no quarantine flag, so macOS does not ask
//! the user to approve the new version again, as it would for a downloaded DMG.

use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_updater::{Update, UpdaterExt};
use tauri_specta::Event;
use tracing::{info, warn};

use crate::error::AppError;

/// Linux installs from a .deb, which the plugin does not update.
pub const SUPPORTED: bool = cfg!(any(windows, target_os = "macos")) && !cfg!(debug_assertions);
const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
}

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

pub fn start<R: Runtime>(app: &AppHandle<R>) {
    app.manage(Pending::default());
    if !SUPPORTED {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_CHECK);
        loop {
            tauri::async_runtime::block_on(check(&app));
            std::thread::sleep(CHECK_EVERY);
        }
    });
}

async fn check<R: Runtime>(app: &AppHandle<R>) {
    let found = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(err) => Err(err),
    };
    match found {
        Ok(Some(update)) => {
            info!(version = %update.version, "update available");
            let info = UpdateInfo {
                version: update.version.clone(),
            };
            *lock(app) = Some(update);
            if let Err(err) = info.emit(app) {
                warn!(%err, "could not announce the update");
            }
        }
        Ok(None) => {}
        Err(err) => warn!(%err, "update check failed"),
    }
}

pub fn available<R: Runtime>(app: &AppHandle<R>) -> Option<UpdateInfo> {
    lock(app).as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
    })
}

/// Downloads, installs and restarts into the new version.
pub async fn install<R: Runtime>(app: &AppHandle<R>) -> Result<(), AppError> {
    let update = lock(app)
        .clone()
        .ok_or_else(|| AppError::update("no update"))?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(AppError::update)?;
    app.restart();
}

fn lock<R: Runtime>(app: &AppHandle<R>) -> std::sync::MutexGuard<'_, Option<Update>> {
    app.state::<Pending>()
        .inner()
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
