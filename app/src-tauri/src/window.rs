//! The settings window and its native material: Mica on Windows 11, vibrancy on macOS.
//! Elsewhere (Windows 10, Linux) the page paints solid colours instead.

use tauri::{AppHandle, Manager, Runtime, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "settings";

pub struct Material(pub bool);

#[cfg(target_os = "macos")]
const POPOVER_RADIUS: f64 = 12.0;

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("F75 Morph")
        .inner_size(420.0, 560.0)
        .resizable(false)
        .maximizable(false)
        .visible(false)
        .center();
    // On macOS it drops down from the menu bar icon, like the system's own menu bar items.
    #[cfg(target_os = "macos")]
    let builder = builder
        .decorations(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .shadow(true);
    #[cfg(any(windows, target_os = "macos"))]
    let builder = builder
        .transparent(true)
        .background_color(tauri::window::Color(0, 0, 0, 0));
    let window = builder.build()?;
    let on = apply(&window);
    app.manage(Material(on));
    Ok(())
}

fn apply<R: Runtime>(window: &WebviewWindow<R>) -> bool {
    #[cfg(windows)]
    {
        // Mica does not follow the system theme on its own; a light Mica under the dark-theme
        // page would leave white text on white. Fails on Windows 10, which has no Mica.
        let dark = window.theme().is_ok_and(|t| t == tauri::Theme::Dark);
        window_vibrancy::apply_mica(window, Some(dark)).is_ok()
    }
    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{NSVisualEffectMaterial, NSVisualEffectState, apply_vibrancy};
        apply_vibrancy(
            window,
            NSVisualEffectMaterial::WindowBackground,
            Some(NSVisualEffectState::Active),
            Some(POPOVER_RADIUS),
        )
        .is_ok()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = window;
        false
    }
}

#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri passes command arguments by value"
)]
pub fn window_material(state: State<'_, Material>) -> bool {
    state.0
}
