//! Over Bluetooth macOS exposes this keyboard's settings channel as part of the keyboard
//! itself, so opening it needs the Input Monitoring permission. Other systems ask for
//! nothing.

use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "only macOS can refuse")
)]
pub enum InputAccess {
    Granted,
    Denied,
    /// Never asked yet; requesting shows the system prompt.
    Unknown,
}

#[cfg(target_os = "macos")]
mod macos {
    #![allow(unsafe_code, reason = "IOKit's access API has no safe binding")]

    use super::InputAccess;

    /// `kIOHIDRequestTypeListenEvent`
    const LISTEN_EVENT: u32 = 1;
    const SETTINGS_URL: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOHIDCheckAccess(request: u32) -> u32;
        fn IOHIDRequestAccess(request: u32) -> bool;
    }

    pub fn check() -> InputAccess {
        // SAFETY: takes a plain integer and touches no memory of ours.
        match unsafe { IOHIDCheckAccess(LISTEN_EVENT) } {
            0 => InputAccess::Granted,
            1 => InputAccess::Denied,
            _ => InputAccess::Unknown,
        }
    }

    /// The system prompt appears only the first time; after a refusal only the settings
    /// page can change the answer.
    pub fn request() {
        if check() == InputAccess::Unknown {
            // SAFETY: as in `check`.
            unsafe { IOHIDRequestAccess(LISTEN_EVENT) };
        } else {
            let _ = std::process::Command::new("open").arg(SETTINGS_URL).spawn();
        }
    }
}

#[must_use]
pub fn check() -> InputAccess {
    #[cfg(target_os = "macos")]
    return macos::check();
    #[cfg(not(target_os = "macos"))]
    InputAccess::Granted
}

pub fn request() {
    #[cfg(target_os = "macos")]
    macos::request();
}
