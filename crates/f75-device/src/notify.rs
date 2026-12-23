//! Listens for notices the keyboard sends on its own, e.g. after Fn+E changed the mode,
//! and for the receiver's word that the keyboard joined or left it.
//! Only reads; nothing is ever sent from here.

use std::collections::HashMap;

use f75_protocol::frame::Frame;
use f75_protocol::wired;
use hidapi::HidDevice;
use tracing::debug;

use crate::discovery::{Link, hid_api, open_vendor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    SettingsChanged,
    /// The keyboard joined (`true`) or left the receiver.
    Linked(bool),
}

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

    /// Notices since the last call, at most one of each kind per link. A handle whose
    /// device went away is dropped.
    pub fn poll(&mut self) -> Vec<(Link, Notice)> {
        let mut seen = Vec::new();
        self.open.retain(|&link, devs| {
            devs.retain(|dev| match notices(dev, link) {
                Some(notices) => {
                    for notice in notices {
                        if !seen.contains(&(link, notice)) {
                            seen.push((link, notice));
                        }
                    }
                    true
                }
                None => false,
            });
            !devs.is_empty()
        });
        seen
    }

    /// The replies to our own reads and writes land in these buffers too.
    pub fn drain(&mut self) {
        let _ = self.poll();
    }
}

/// `None` when the handle no longer works.
fn notices(dev: &HidDevice, link: Link) -> Option<Vec<Notice>> {
    let mut buf = [0u8; 64];
    let mut found = Vec::new();
    loop {
        match dev.read_timeout(&mut buf, 0) {
            Ok(0) => return Some(found),
            Ok(n) => found.extend(notice(buf.get(..n).unwrap_or(&[]), link)),
            Err(_) => return None,
        }
    }
}

fn notice(report: &[u8], link: Link) -> Option<Notice> {
    if link == Link::Wired {
        return wired::is_settings_changed(report).then_some(Notice::SettingsChanged);
    }
    let frame = Frame::decode(report).ok()?;
    if frame.is_settings_changed() {
        return Some(Notice::SettingsChanged);
    }
    if link == Link::Receiver {
        return frame.keyboard_linked().map(Notice::Linked);
    }
    None
}
