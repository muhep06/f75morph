//! Keeps the macOS key mapping on the F75: sets it at start and on every arrival of the
//! keyboard, and clears it when the app quits.

use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use f75_device::remap::{self, KeyMapping, RemapError};
use tracing::{info, warn};

/// Lets every HID service of a new connection appear before `hidutil` matches them.
const SETTLE: Duration = Duration::from_millis(500);
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

enum Message {
    Set(Option<KeyMapping>, Sender<Result<(), RemapError>>),
    Arrived,
}

pub struct Remapper {
    tx: Sender<Message>,
}

impl Remapper {
    pub fn start(initial: Option<KeyMapping>) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("f75-remap".into())
            .spawn(move || {
                let mut current = initial;
                reapply(current.as_ref());
                while let Ok(message) = rx.recv() {
                    match message {
                        Message::Set(next, reply) => {
                            let result = remap::apply(next.as_ref());
                            if result.is_ok() {
                                current = next;
                            }
                            let _ = reply.send(result);
                        }
                        Message::Arrived => {
                            thread::sleep(SETTLE);
                            reapply(current.as_ref());
                        }
                    }
                }
            })
            .inspect_err(|err| warn!(%err, "could not start the key mapping thread"))
            .ok();
        Self { tx }
    }

    /// `None` removes the mapping from the keyboard.
    pub fn set(&self, mapping: Option<KeyMapping>) -> Result<(), RemapError> {
        let (reply, answer) = mpsc::channel();
        self.tx
            .send(Message::Set(mapping, reply))
            .map_err(|_| stopped())?;
        answer.recv_timeout(REPLY_TIMEOUT).map_err(|_| stopped())?
    }

    /// Cheap enough for a hotplug callback; the work happens on the mapping thread.
    pub fn notifier(&self) -> impl Fn() + Send + Sync + 'static {
        let tx = self.tx.clone();
        move || {
            let _ = tx.send(Message::Arrived);
        }
    }
}

fn reapply(mapping: Option<&KeyMapping>) {
    let Some(mapping) = mapping else { return };
    match remap::apply(Some(mapping)) {
        Ok(()) => info!(from = ?mapping.from(), to = ?mapping.to(), "key mapping set"),
        Err(err) => warn!(%err, "could not set the key mapping"),
    }
}

fn stopped() -> RemapError {
    RemapError::Hidutil("the key mapping thread is not running".into())
}
