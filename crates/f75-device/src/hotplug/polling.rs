use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use hidapi::HidApi;

use super::HotplugEvent;
use crate::discovery::{Link, find};

const INTERVAL: Duration = Duration::from_secs(2);

pub struct Poller {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Poller {
    pub fn start(tx: Sender<HotplugEvent>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            let mut known: HashSet<Link> = HashSet::new();
            while !flag.load(Ordering::Relaxed) {
                let now: HashSet<Link> = HidApi::new()
                    .map(|api| find(&api).into_iter().map(|f| f.link).collect())
                    .unwrap_or_default();
                let events = now
                    .difference(&known)
                    .map(|&l| HotplugEvent::Arrived(l))
                    .chain(known.difference(&now).map(|&l| HotplugEvent::Left(l)));
                for event in events {
                    if tx.send(event).is_err() {
                        return;
                    }
                }
                known = now;
                thread::sleep(INTERVAL);
            }
        });
        Self {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
