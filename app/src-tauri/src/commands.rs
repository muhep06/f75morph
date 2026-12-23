//! IPC entry points: validate, forward to `core`, return. No logic here.
#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri passes command arguments by value"
)]

use tauri::{AppHandle, State};

use crate::access::{self, InputAccess};
use crate::core::{self, Core};
use crate::dto::{DeviceState, KeyMappingDto, ModeDto};
use crate::error::AppError;
use crate::updater::{self, UpdateInfo};

#[tauri::command]
pub fn get_state(core: State<'_, Core>) -> DeviceState {
    core.worker.state()
}

#[tauri::command]
pub fn set_target(app: AppHandle, mode: ModeDto) -> Result<DeviceState, AppError> {
    core::set_target(&app, mode)
}

#[tauri::command]
pub fn set_auto(app: AppHandle, enabled: bool) -> Result<DeviceState, AppError> {
    core::set_auto(&app, enabled)
}

#[tauri::command]
pub fn switch_now(app: AppHandle, mode: ModeDto) -> Result<(), AppError> {
    core::switch_now(&app, mode)
}

#[tauri::command]
pub fn refresh(app: AppHandle) -> Result<(), AppError> {
    core::refresh(&app)
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> Result<bool, AppError> {
    core::autostart(&app)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, AppError> {
    core::set_autostart(&app, enabled)
}

/// `null` where the system cannot remap keys.
#[tauri::command]
pub fn get_key_mapping(app: AppHandle) -> Option<KeyMappingDto> {
    core::key_mapping(&app)
}

#[tauri::command]
pub fn set_key_mapping(app: AppHandle, mapping: KeyMappingDto) -> Result<KeyMappingDto, AppError> {
    core::set_key_mapping(&app, mapping)
}

#[tauri::command]
pub fn input_access() -> InputAccess {
    access::check()
}

#[tauri::command]
pub fn request_input_access() -> InputAccess {
    access::request();
    access::check()
}

#[tauri::command]
pub fn get_update(app: AppHandle) -> Option<UpdateInfo> {
    updater::available(&app)
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), AppError> {
    updater::install(&app).await
}

/// macOS applies a newly granted Input Monitoring permission only to a fresh process.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}
