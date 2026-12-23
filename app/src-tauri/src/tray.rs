use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};
use tracing::warn;

use crate::core;
use crate::dto::{DeviceState, ModeDto};
use crate::i18n;

const MODES: [ModeDto; 3] = [ModeDto::Windows, ModeDto::Mac, ModeDto::Android];

pub struct Handles<R: Runtime> {
    tray: TrayIcon<R>,
    status: MenuItem<R>,
    targets: Vec<(ModeDto, CheckMenuItem<R>)>,
    auto: CheckMenuItem<R>,
    autostart: CheckMenuItem<R>,
}

fn target_id(mode: ModeDto) -> String {
    format!("target:{mode:?}")
}

fn switch_id(mode: ModeDto) -> String {
    format!("switch:{mode:?}")
}

pub fn build<R: Runtime>(
    app: &AppHandle<R>,
    state: &DeviceState,
    autostart: bool,
) -> tauri::Result<()> {
    let t = i18n::current();
    let status = MenuItem::with_id(app, "status", t.status(state), false, None::<&str>)?;

    let mut targets = Vec::new();
    for mode in MODES {
        let item = CheckMenuItem::with_id(
            app,
            target_id(mode),
            i18n::Text::mode(mode),
            true,
            state.target == mode,
            None::<&str>,
        )?;
        targets.push((mode, item));
    }
    let target_refs: Vec<&dyn tauri::menu::IsMenuItem<R>> = targets
        .iter()
        .map(|(_, i)| i as &dyn tauri::menu::IsMenuItem<R>)
        .collect();
    let target_menu = Submenu::with_items(app, t.this_computer, true, &target_refs)?;

    let mut switches = Vec::new();
    for mode in MODES {
        switches.push(MenuItem::with_id(
            app,
            switch_id(mode),
            i18n::Text::mode(mode),
            true,
            None::<&str>,
        )?);
    }
    let switch_refs: Vec<&dyn tauri::menu::IsMenuItem<R>> = switches
        .iter()
        .map(|i| i as &dyn tauri::menu::IsMenuItem<R>)
        .collect();
    let switch_menu = Submenu::with_items(app, t.switch_now, true, &switch_refs)?;

    let auto = CheckMenuItem::with_id(
        app,
        "auto",
        t.auto_mode,
        true,
        state.auto_enabled,
        None::<&str>,
    )?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        "autostart",
        t.start_at_login,
        true,
        autostart,
        None::<&str>,
    )?;
    let refresh = MenuItem::with_id(app, "refresh", t.refresh, true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", t.settings, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &target_menu,
            &auto,
            &switch_menu,
            &refresh,
            &PredefinedMenuItem::separator(app)?,
            &autostart_item,
            &settings,
            &quit,
        ],
    )?;

    let builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip(t.tooltip(state))
        .on_menu_event(|app, event| on_menu_event(app, &event))
        .on_tray_icon_event(|tray, event| {
            #[cfg(target_os = "macos")]
            crate::popover::on_tray_event(tray.app_handle(), &event);
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                #[cfg(target_os = "macos")]
                crate::popover::toggle(tray.app_handle());
                #[cfg(not(target_os = "macos"))]
                core::show_settings(tray.app_handle());
            }
        });
    let tray = with_icon(builder)?.build(app)?;

    app.manage(Handles {
        tray,
        status,
        targets,
        auto,
        autostart: autostart_item,
    });
    Ok(())
}

fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    let id = event.id().as_ref();
    let result = if let Some(mode) = MODES.into_iter().find(|&m| id == target_id(m)) {
        core::set_target(app, mode).map(drop)
    } else if let Some(mode) = MODES.into_iter().find(|&m| id == switch_id(m)) {
        core::switch_now(app, mode)
    } else {
        match id {
            "auto" => {
                let enabled = app.state::<core::Core>().worker.state().auto_enabled;
                core::set_auto(app, !enabled).map(drop)
            }
            "autostart" => core::autostart(app)
                .and_then(|on| core::set_autostart(app, !on))
                .map(drop),
            "refresh" => core::refresh(app),
            "settings" => {
                core::show_settings(app);
                Ok(())
            }
            "quit" => {
                app.exit(0);
                Ok(())
            }
            _ => Ok(()),
        }
    };
    if let Err(err) = result {
        warn!(%err, id, "tray action failed");
    }
    // A check item toggles itself on click; re-sync it with the real state either way.
    show_state(app, &app.state::<core::Core>().worker.state());
    if let Ok(on) = core::autostart(app) {
        show_autostart(app, on);
    }
}

pub fn show_state<R: Runtime>(app: &AppHandle<R>, state: &DeviceState) {
    let Some(h) = app.try_state::<Handles<R>>() else {
        return;
    };
    let t = i18n::current();
    let text = t.status(state);
    let _ = h.status.set_text(&text);
    let _ = h.tray.set_tooltip(Some(t.tooltip(state)));
    for (mode, item) in &h.targets {
        let _ = item.set_checked(state.target == *mode);
    }
    let _ = h.auto.set_checked(state.auto_enabled);
}

pub fn show_autostart<R: Runtime>(app: &AppHandle<R>, enabled: bool) {
    if let Some(h) = app.try_state::<Handles<R>>() {
        let _ = h.autostart.set_checked(enabled);
    }
}

/// macOS draws menu bar icons as templates in the system's colour; elsewhere the small
/// app icon carries its own dark keycap, so it reads on light and dark taskbars alike.
fn with_icon<R: Runtime>(builder: TrayIconBuilder<R>) -> tauri::Result<TrayIconBuilder<R>> {
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(Image::from_bytes(include_bytes!(
        "../icons/tray-template.png"
    ))?);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
    Ok(builder)
}
