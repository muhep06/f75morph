//! Types shared with the frontend. Kept separate so the device crates stay serde-free.

use f75_device::Link;
use f75_device::remap::{Key, KeyMapping, RemapError};
use f75_protocol::Mode;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModeDto {
    Windows,
    Mac,
    Android,
}

impl From<Mode> for ModeDto {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Windows => Self::Windows,
            Mode::Mac => Self::Mac,
            Mode::Android => Self::Android,
        }
    }
}

impl From<ModeDto> for Mode {
    fn from(mode: ModeDto) -> Self {
        match mode {
            ModeDto::Windows => Self::Windows,
            ModeDto::Mac => Self::Mac,
            ModeDto::Android => Self::Android,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LinkDto {
    Receiver,
    Bluetooth,
    Wired,
}

impl From<Link> for LinkDto {
    fn from(link: Link) -> Self {
        match link {
            Link::Receiver => Self::Receiver,
            Link::Bluetooth => Self::Bluetooth,
            Link::Wired => Self::Wired,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum KeyDto {
    LeftControl,
    LeftShift,
    LeftOption,
    LeftCommand,
    RightControl,
    RightShift,
    RightOption,
    RightCommand,
    CapsLock,
    Menu,
}

impl From<KeyDto> for Key {
    fn from(key: KeyDto) -> Self {
        match key {
            KeyDto::LeftControl => Self::LeftControl,
            KeyDto::LeftShift => Self::LeftShift,
            KeyDto::LeftOption => Self::LeftOption,
            KeyDto::LeftCommand => Self::LeftCommand,
            KeyDto::RightControl => Self::RightControl,
            KeyDto::RightShift => Self::RightShift,
            KeyDto::RightOption => Self::RightOption,
            KeyDto::RightCommand => Self::RightCommand,
            KeyDto::CapsLock => Self::CapsLock,
            KeyDto::Menu => Self::Menu,
        }
    }
}

/// The macOS key mapping as stored in the settings and shown in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeyMappingDto {
    pub enabled: bool,
    pub from: KeyDto,
    pub to: KeyDto,
}

impl Default for KeyMappingDto {
    fn default() -> Self {
        Self {
            enabled: true,
            from: KeyDto::RightControl,
            to: KeyDto::RightOption,
        }
    }
}

impl KeyMappingDto {
    /// `None` when the mapping is switched off.
    pub fn mapping(self) -> Result<Option<KeyMapping>, RemapError> {
        if !self.enabled {
            return Ok(None);
        }
        KeyMapping::new(self.from.into(), self.to.into()).map(Some)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// Enumerated but silent; usually asleep. Retrying.
    NotAnswering,
    /// Gave up, or a manual request found nothing that answered.
    Unreachable,
}

/// Emitted as `device://state` whenever anything here changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "device://state")]
pub struct DeviceState {
    pub link: Option<LinkDto>,
    /// Last mode read from or verified on the keyboard; `None` if unknown.
    pub mode: Option<ModeDto>,
    pub target: ModeDto,
    pub auto_enabled: bool,
    pub problem: Option<Problem>,
}
