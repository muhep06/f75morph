//! Connect/disconnect events for the keyboard's interfaces.
//!
//! Windows and macOS use the OS notification APIs. Linux polls the HID device list (no
//! traffic to the keyboard) until its native watcher is written.

use crate::discovery::Link;
use crate::error::DeviceError;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(windows, target_os = "macos")))]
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

/// Called from an OS thread; keep it short (e.g. forward into a channel).
type Sink = Box<dyn Fn(HotplugEvent) + Send + Sync>;

/// Events stop when this is dropped.
pub struct Watcher {
    #[cfg(windows)]
    _inner: windows::Registration,
    #[cfg(target_os = "macos")]
    _inner: macos::Watcher,
    #[cfg(not(any(windows, target_os = "macos")))]
    _inner: polling::Poller,
}

pub fn watch(
    on_event: impl Fn(HotplugEvent) + Send + Sync + 'static,
) -> Result<Watcher, DeviceError> {
    let sink: Sink = Box::new(on_event);
    #[cfg(windows)]
    let inner = windows::Registration::new(sink)?;
    #[cfg(target_os = "macos")]
    let inner = macos::Watcher::start(sink)?;
    #[cfg(not(any(windows, target_os = "macos")))]
    let inner = polling::Poller::start(sink);
    Ok(Watcher { _inner: inner })
}
