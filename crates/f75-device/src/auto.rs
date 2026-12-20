//! Applies this computer's mode whenever the keyboard connects.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use f75_protocol::Mode;
use hidapi::HidApi;
use tracing::{debug, info, warn};

use crate::discovery::{Link, find, open};
use crate::error::DeviceError;
use crate::hotplug::HotplugEvent;
use crate::mode::{Outcome, set_mode};

#[derive(Debug, Clone, Copy)]
pub struct AutoConfig {
    pub target: Mode,
    /// Lets all HID collections of a new connection finish appearing.
    pub settle: Duration,
    /// A sleeping keyboard stays enumerated but does not answer; keep retrying.
    pub retry_every: Duration,
    pub give_up_after: Duration,
}

impl AutoConfig {
    #[must_use]
    pub const fn for_target(target: Mode) -> Self {
        Self {
            target,
            settle: Duration::from_millis(1500),
            retry_every: Duration::from_secs(5),
            give_up_after: Duration::from_secs(120),
        }
    }
}

#[derive(Debug)]
pub enum Status {
    Applied { link: Link, outcome: Outcome },
    Retrying { link: Link, error: DeviceError },
    GaveUp { link: Link, error: DeviceError },
    Disconnected(Link),
}

struct Pending {
    due: Instant,
    deadline: Instant,
}

/// Runs until the event sender is dropped.
pub fn run(
    config: &AutoConfig,
    events: &Receiver<HotplugEvent>,
    mut on_status: impl FnMut(Status),
) {
    let mut pending: HashMap<Link, Pending> = HashMap::new();
    let mut connected: HashSet<Link> = HashSet::new();
    let start = Instant::now();
    if let Ok(api) = HidApi::new() {
        for found in find(&api) {
            connected.insert(found.link);
            schedule(&mut pending, found.link, start, config);
        }
    }

    loop {
        let now = Instant::now();
        let wait = pending
            .values()
            .map(|p| p.due.saturating_duration_since(now))
            .min()
            .unwrap_or(Duration::from_secs(3600));
        match events.recv_timeout(wait) {
            Ok(HotplugEvent::Arrived(link)) => {
                connected.insert(link);
                schedule(&mut pending, link, Instant::now(), config);
            }
            // Each HID collection reports its own removal; announce the link only once,
            // after its last collection is gone.
            Ok(HotplugEvent::Left(link)) => {
                if connected.contains(&link) && !is_present(link) {
                    connected.remove(&link);
                    pending.remove(&link);
                    on_status(Status::Disconnected(link));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        process_due(&mut pending, config, &mut on_status);
    }
}

fn schedule(pending: &mut HashMap<Link, Pending>, link: Link, now: Instant, config: &AutoConfig) {
    debug!(?link, "connection seen");
    pending.insert(
        link,
        Pending {
            due: now + config.settle,
            deadline: now + config.give_up_after,
        },
    );
}

fn process_due(
    pending: &mut HashMap<Link, Pending>,
    config: &AutoConfig,
    on_status: &mut impl FnMut(Status),
) {
    let now = Instant::now();
    let due: Vec<Link> = pending
        .iter()
        .filter(|(_, p)| p.due <= now)
        .map(|(&l, _)| l)
        .collect();
    for link in due {
        match apply(link, config.target) {
            Ok(outcome) => {
                info!(?link, ?outcome, "mode applied");
                pending.remove(&link);
                on_status(Status::Applied { link, outcome });
            }
            Err(error) => {
                let Some(p) = pending.get_mut(&link) else {
                    continue;
                };
                if now >= p.deadline {
                    warn!(?link, %error, "giving up");
                    pending.remove(&link);
                    on_status(Status::GaveUp { link, error });
                } else {
                    debug!(?link, %error, "will retry");
                    p.due = now + config.retry_every;
                    on_status(Status::Retrying { link, error });
                }
            }
        }
    }
}

fn apply(link: Link, target: Mode) -> Result<Outcome, DeviceError> {
    let api = HidApi::new()?;
    let mut transport = open(&api, link)?;
    set_mode(&mut transport, target, false)
}

fn is_present(link: Link) -> bool {
    HidApi::new().is_ok_and(|api| find(&api).iter().any(|f| f.link == link))
}
