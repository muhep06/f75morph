//! On macOS the window drops down from the menu bar icon and goes away when it loses
//! focus, as the system's own menu bar items do.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, Runtime, WebviewWindow};

use crate::tray::TRAY_ID;
use crate::window::LABEL;

/// A click on the icon first takes focus from the open window, which hides it; the
/// click itself must then not bring it straight back.
const REOPEN_GUARD: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct HiddenAt(Mutex<Option<Instant>>);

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
    if let Some(at) = below_icon(window) {
        let _ = window.set_position(at);
    }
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

/// Centred under the menu bar icon, kept on the icon's screen.
fn below_icon<R: Runtime>(window: &WebviewWindow<R>) -> Option<PhysicalPosition<i32>> {
    let rect = window.app_handle().tray_by_id(TRAY_ID)?.rect().ok()??;
    let scale = window.scale_factor().ok()?;
    let icon = rect.position.to_physical::<f64>(scale);
    let icon_size = rect.size.to_physical::<f64>(scale);
    let size = window.outer_size().ok()?;
    let mut x = icon.x + icon_size.width / 2.0 - f64::from(size.width) / 2.0;
    let y = icon.y + icon_size.height;
    if let Ok(Some(screen)) = window.app_handle().monitor_from_point(icon.x, icon.y) {
        let left = f64::from(screen.position().x);
        let right = left + f64::from(screen.size().width) - f64::from(size.width);
        x = x.clamp(left, right.max(left));
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "screen coordinates fit in i32"
    )]
    Some(PhysicalPosition::new(x.round() as i32, y.round() as i32))
}
