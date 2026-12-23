const COMMANDS: &[&str] = &[
    "get_state",
    "set_target",
    "set_auto",
    "switch_now",
    "refresh",
    "get_autostart",
    "set_autostart",
    "get_key_mapping",
    "set_key_mapping",
    "window_material",
    "input_access",
    "request_input_access",
    "restart_app",
    "get_update",
    "install_update",
];

fn main() {
    // Declaring the commands makes each one opt-in per window via capabilities.
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    if let Err(err) = tauri_build::try_build(attributes) {
        println!("cargo::error={err}");
    }
}
