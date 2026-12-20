//! Connect/disconnect events for the keyboard's interfaces.
//!
//! Windows uses the OS notification API. Other platforms poll the HID device list (no
//! traffic to the keyboard) until their native watchers are written.

use std::sync::mpsc::Sender;

use crate::discovery::Link;
use crate::error::DeviceError;

#[cfg(not(windows))]
mod polling;
#[cfg(windows)]
mod windows;

/// One physical connection can raise several events (one per HID collection);
/// consumers should treat repeats as idempotent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotplugEvent {
    Arrived(Link),
    Left(Link),
}

/// Events stop when this is dropped.
pub struct Watcher {
    #[cfg(windows)]
    _inner: windows::Registration,
    #[cfg(not(windows))]
    _inner: polling::Poller,
}

pub fn watch(tx: Sender<HotplugEvent>) -> Result<Watcher, DeviceError> {
    #[cfg(windows)]
    let inner = windows::Registration::new(tx)?;
    #[cfg(not(windows))]
    let inner = polling::Poller::start(tx);
    Ok(Watcher { _inner: inner })
}
