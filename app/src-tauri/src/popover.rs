//! On macOS the window drops down from the menu bar icon and goes away when it loses
//! focus, as the system's own menu bar items do.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::tray::TrayIconEvent;
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use tauri_plugin_positioner::{Position, WindowExt};

use crate::window::LABEL;

/// A click on the icon first takes focus from the open window, which hides it; the
/// click itself must then not bring it straight back.
const REOPEN_GUARD: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct HiddenAt(Mutex<Option<Instant>>);

pub fn on_tray_event<R: Runtime>(app: &AppHandle<R>, event: &TrayIconEvent) {
    tauri_plugin_positioner::on_tray_event(app, event);
}

pub fn toggle<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        hide(&window);
        return;
    }
    let just_hidden = app
        .try_state::<HiddenAt>()
        .and_then(|h| {
            *h.0.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        })
        .is_some_and(|at| at.elapsed() < REOPEN_GUARD);
    if !just_hidden {
        show(&window);
    }
}

pub fn show<R: Runtime>(window: &WebviewWindow<R>) {
    // Before the first click the icon's place is unknown; the window then stays centred.
    let _ = window.move_window(Position::TrayBottomCenter);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn hide<R: Runtime>(window: &WebviewWindow<R>) {
    if let Some(h) = window.app_handle().try_state::<HiddenAt>() {
        *h.0.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Instant::now());
    }
    let _ = window.hide();
}
