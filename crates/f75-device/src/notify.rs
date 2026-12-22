//! Listens for notices the keyboard sends on its own, e.g. after Fn+E changed the mode.
//! Only reads; nothing is ever sent from here.

use std::collections::HashMap;

use f75_protocol::frame::Frame;
use f75_protocol::wired;
use hidapi::HidDevice;
use tracing::debug;

use crate::discovery::{Link, hid_api, open_vendor};

#[derive(Default)]
pub(crate) struct Listeners {
    open: HashMap<Link, Vec<HidDevice>>,
}

impl Listeners {
    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    pub fn ensure(&mut self, link: Link) {
        if self.open.contains_key(&link) {
            return;
        }
        let Ok(api) = hid_api() else { return };
        let devs = open_vendor(&api, link);
        if !devs.is_empty() {
            debug!(?link, handles = devs.len(), "listening for notices");
            self.open.insert(link, devs);
        }
    }

    pub fn remove(&mut self, link: Link) {
        self.open.remove(&link);
    }

    /// Links that said their settings changed since the last call. A handle whose
    /// device went away is dropped.
    pub fn poll(&mut self) -> Vec<Link> {
        let mut changed = Vec::new();
        self.open.retain(|&link, devs| {
            devs.retain(|dev| match notice_seen(dev, link) {
                Some(seen) => {
                    if seen && !changed.contains(&link) {
                        changed.push(link);
                    }
                    true
                }
                None => false,
            });
            !devs.is_empty()
        });
        changed
    }

    /// The replies to our own reads and writes land in these buffers too.
    pub fn drain(&mut self) {
        let _ = self.poll();
    }
}

/// `None` when the handle no longer works.
fn notice_seen(dev: &HidDevice, link: Link) -> Option<bool> {
    let mut buf = [0u8; 64];
    let mut seen = false;
    loop {
        match dev.read_timeout(&mut buf, 0) {
            Ok(0) => return Some(seen),
            Ok(n) => seen |= is_notice(buf.get(..n).unwrap_or(&[]), link),
            Err(_) => return None,
        }
    }
}

fn is_notice(report: &[u8], link: Link) -> bool {
    match link {
        Link::Wired => wired::is_settings_changed(report),
        Link::Receiver | Link::Bluetooth => {
            Frame::decode(report).is_ok_and(|f| f.is_settings_changed())
        }
    }
}
