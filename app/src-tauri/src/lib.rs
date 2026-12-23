//! F75 Morph tray app.

mod access;
mod commands;
mod core;
mod dto;
mod error;
mod i18n;
#[cfg(target_os = "macos")]
mod popover;
mod remapper;
mod settings;
mod tray;
mod updater;
mod window;
mod worker;

use std::sync::Mutex;

use f75_device::remap;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_specta::{Builder, collect_commands, collect_events};
use tracing::warn;
use tracing_subscriber::EnvFilter;

use crate::core::Core;
use crate::remapper::Remapper;
use crate::settings::Store;
use crate::worker::Worker;

/// Passed by the login item: start in the tray without opening the window.
const HIDDEN_ARG: &str = "--hidden";
const DEFAULT_LOG: &str = if cfg!(debug_assertions) {
    "info,f75_device=debug"
} else {
    "info"
};

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::get_state,
            commands::set_target,
            commands::set_auto,
            commands::switch_now,
            commands::refresh,
            commands::get_autostart,
            commands::set_autostart,
            commands::get_key_mapping,
            commands::set_key_mapping,
            commands::input_access,
            commands::request_input_access,
            commands::restart_app,
            commands::get_update,
            commands::install_update,
            window::window_material,
        ])
        .events(collect_events![dto::DeviceState, updater::UpdateInfo])
}

pub fn run() -> Result<(), tauri::Error> {
    let builder = specta_builder();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            core::show_settings(app);
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([HIDDEN_ARG])
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(builder.invoke_handler());
    #[cfg(target_os = "macos")]
    let app = app.manage(popover::HiddenAt::default());
    let app = app
        .setup(move |app| {
            // A tray app: no Dock icon, also while the window is open.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            builder.mount_events(app)?;
            setup(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window only hides it; the tray keeps running.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
            #[cfg(target_os = "macos")]
            if let (WindowEvent::Focused(false), Some(w)) = (
                event,
                window.app_handle().get_webview_window(window.label()),
            ) {
                popover::hide(&w);
            }
        })
        .build(tauri::generate_context!())?;
    app.run(|handle, event| {
        if matches!(event, RunEvent::Exit) {
            core::on_exit(handle);
        }
    });
    Ok(())
}

/// An app started from Finder or the Start menu has no console, so the log goes to a
/// file that is replaced on every start. It never contains key presses.
fn init_logging(app: &AppHandle) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG));
    let file = app.path().app_log_dir().ok().and_then(|dir| {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::File::create(dir.join("f75morph.log")).ok()
    });
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    match file {
        Some(file) => builder
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .init(),
        None => builder.init(),
    }
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    init_logging(app);
    let store = Store::new(&app.path().app_config_dir()?);
    let settings = store.load();
    let remapper = remap::SUPPORTED.then(|| {
        let mapping = settings.key_mapping.mapping().unwrap_or_else(|err| {
            warn!(%err, "ignoring the stored key mapping");
            None
        });
        Remapper::start(mapping)
    });
    let notify = remapper.as_ref().map(Remapper::notifier);
    let handle = app.clone();
    let worker = Worker::start(
        settings,
        move |state| core::publish(&handle, state),
        move || {
            if let Some(notify) = &notify {
                notify();
            }
        },
    );
    let initial = worker.state();
    app.manage(Core::new(worker, remapper, store, settings));
    window::create(app)?;
    let autostart = core::autostart(app).unwrap_or(false);
    tray::build(app, &initial, autostart)?;
    updater::start(app);
    if !std::env::args().any(|a| a == HIDDEN_ARG) {
        // The menu bar icon has no place on screen until the run loop lays it out, and the
        // window opens below it.
        #[cfg(target_os = "macos")]
        {
            let handle = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                let main = handle.clone();
                let _ = handle.run_on_main_thread(move || core::show_settings(&main));
            });
        }
        #[cfg(not(target_os = "macos"))]
        core::show_settings(app);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    /// Regenerates the frontend's typed IPC bindings; the generated file is committed.
    #[test]
    fn export_typescript_bindings() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/src/lib/ipc/bindings.ts");
        super::specta_builder()
            .export(specta_typescript::Typescript::default(), &path)
            .expect("export bindings");
    }
}
