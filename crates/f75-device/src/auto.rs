//! Applies this computer's mode whenever the keyboard connects, and serves manual
//! requests. All device traffic of a running app goes through this one thread.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use f75_protocol::Mode;
use tracing::{debug, info, warn};

use crate::discovery::{Link, find, hid_api, open};
use crate::error::DeviceError;
use crate::hotplug::HotplugEvent;
use crate::mode::{Outcome, read_mode, set_mode};
use crate::notify::Listeners;

/// Lets a quick Fn+E, Fn+W settle into one read.
const NOTICE_DELAY: Duration = Duration::from_millis(300);
/// The keyboard may also announce changes made by our own writes; those need no read.
const OWN_ECHO: Duration = Duration::from_secs(1);
const POLL_EVERY: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy)]
pub struct AutoConfig {
    pub target: Mode,
    pub enabled: bool,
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
            enabled: true,
            settle: Duration::from_millis(1500),
            retry_every: Duration::from_secs(5),
            give_up_after: Duration::from_secs(120),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Device(HotplugEvent),
    SetTarget(Mode),
    SetEnabled(bool),
    /// Manual switch; works even when automatic mode is off.
    ApplyNow(Mode),
    Refresh,
    Shutdown,
}

#[derive(Debug)]
pub enum Status {
    Applied {
        link: Link,
        outcome: Outcome,
    },
    Observed {
        link: Link,
        mode: Option<Mode>,
    },
    Retrying {
        link: Link,
        error: DeviceError,
    },
    GaveUp {
        link: Link,
        error: DeviceError,
    },
    /// A manual request found no keyboard that answered.
    Unreachable(DeviceError),
    Disconnected(Link),
}

struct Pending {
    due: Instant,
    deadline: Instant,
}

struct Service<F, C> {
    config: AutoConfig,
    pending: HashMap<Link, Pending>,
    connected: HashSet<Link>,
    /// The keyboard uses one link at a time; try the last one that answered first.
    last_good: Option<Link>,
    listeners: Listeners,
    /// Links that announced a change, with when to read them. Fn shortcuts are only
    /// shown, never undone: automatic mode acts on connections alone.
    observe: HashMap<Link, Instant>,
    quiet_until: Instant,
    on_status: F,
    /// Opens `link` and switches it (`Some`) or only reads it (`None`).
    connect: C,
}

/// Runs until `Shutdown` arrives or every sender is dropped.
pub fn run(config: AutoConfig, controls: &Receiver<Control>, on_status: impl FnMut(Status)) {
    let mut service = Service {
        config,
        pending: HashMap::new(),
        connected: HashSet::new(),
        last_good: None,
        listeners: Listeners::default(),
        observe: HashMap::new(),
        quiet_until: Instant::now(),
        on_status,
        connect: manual_on,
    };
    service.scan();

    loop {
        let now = Instant::now();
        let mut wait = service
            .pending
            .values()
            .map(|p| p.due)
            .chain(service.observe.values().copied())
            .map(|due| due.saturating_duration_since(now))
            .min()
            .unwrap_or(Duration::from_secs(3600));
        if !service.listeners.is_empty() {
            wait = wait.min(POLL_EVERY);
        }
        match controls.recv_timeout(wait) {
            Ok(Control::Shutdown) | Err(RecvTimeoutError::Disconnected) => return,
            Ok(control) => service.handle(control),
            Err(RecvTimeoutError::Timeout) => {}
        }
        service.poll_notices();
        service.process_due();
        service.process_observe();
    }
}

impl<F, C> Service<F, C>
where
    F: FnMut(Status),
    C: FnMut(Link, Option<Mode>) -> Result<Status, DeviceError>,
{
    fn scan(&mut self) {
        let Ok(api) = hid_api() else { return };
        for found in find(&api) {
            self.connected.insert(found.link);
        }
        self.schedule_all(Instant::now());
    }

    fn handle(&mut self, control: Control) {
        match control {
            Control::Device(HotplugEvent::Arrived(link)) => {
                self.connected.insert(link);
                self.schedule(link, Instant::now() + self.config.settle);
            }
            // Each HID collection reports its own removal; announce the link only once,
            // after its last collection is gone.
            Control::Device(HotplugEvent::Left(link)) => {
                if self.connected.contains(&link) && !is_present(link) {
                    self.connected.remove(&link);
                    self.pending.remove(&link);
                    self.observe.remove(&link);
                    self.listeners.remove(link);
                    if self.last_good == Some(link) {
                        self.last_good = None;
                    }
                    (self.on_status)(Status::Disconnected(link));
                    // A receiver that stayed plugged in raises no event when the keyboard
                    // moves back to it (e.g. Bluetooth -> 2.4G), so look there ourselves.
                    self.schedule_all(Instant::now() + self.config.settle);
                }
            }
            Control::SetTarget(mode) => {
                self.config.target = mode;
                if self.config.enabled {
                    self.schedule_all(Instant::now());
                }
            }
            Control::SetEnabled(enabled) => {
                self.config.enabled = enabled;
                if enabled {
                    self.schedule_all(Instant::now());
                }
            }
            Control::ApplyNow(mode) => self.manual(Some(mode)),
            Control::Refresh => self.manual(None),
            Control::Shutdown => {}
        }
    }

    /// A due link is switched to the target when automatic mode is on, and only read
    /// (for the status display) when it is off.
    fn schedule_all(&mut self, due: Instant) {
        let links: Vec<Link> = self.connected.iter().copied().collect();
        for link in links {
            self.schedule(link, due);
        }
    }

    fn schedule(&mut self, link: Link, due: Instant) {
        debug!(?link, "apply scheduled");
        self.pending.insert(
            link,
            Pending {
                due,
                deadline: due + self.config.give_up_after,
            },
        );
    }

    fn candidates(&self) -> Vec<Link> {
        let mut links: Vec<Link> = self.last_good.into_iter().collect();
        links.extend(
            self.connected
                .iter()
                .filter(|&&l| Some(l) != self.last_good),
        );
        links
    }

    /// `Some(mode)` switches, `None` only reads.
    fn manual(&mut self, target: Option<Mode>) {
        let mut last_error = DeviceError::NotFound;
        for link in self.candidates() {
            match self.talk(link, target) {
                Ok(status) => {
                    (self.on_status)(status);
                    return;
                }
                Err(error) => last_error = error,
            }
        }
        (self.on_status)(Status::Unreachable(last_error));
    }

    fn process_due(&mut self) {
        let now = Instant::now();
        let due: Vec<Link> = self
            .pending
            .iter()
            .filter(|(_, p)| p.due <= now)
            .map(|(&l, _)| l)
            .collect();
        let target = self.config.enabled.then_some(self.config.target);
        for link in due {
            match self.talk(link, target) {
                Ok(status) => {
                    info!(?link, ?status, "keyboard answered");
                    // Only one link can be live, so the others would just time out.
                    self.pending.clear();
                    (self.on_status)(status);
                    return;
                }
                Err(error) => {
                    let Some(p) = self.pending.get_mut(&link) else {
                        continue;
                    };
                    if now >= p.deadline {
                        warn!(?link, %error, "giving up");
                        self.pending.remove(&link);
                        (self.on_status)(Status::GaveUp { link, error });
                    } else {
                        debug!(?link, %error, "will retry");
                        p.due = now + self.config.retry_every;
                        (self.on_status)(Status::Retrying { link, error });
                    }
                }
            }
        }
    }
    /// Every exchange with the keyboard goes through here, so the notice listeners can
    /// throw away what it echoed back to us.
    fn talk(&mut self, link: Link, target: Option<Mode>) -> Result<Status, DeviceError> {
        let result = (self.connect)(link, target);
        if result.is_ok() {
            self.last_good = Some(link);
            self.listeners.ensure(link);
        }
        self.listeners.drain();
        self.quiet_until = Instant::now() + OWN_ECHO;
        result
    }

    fn poll_notices(&mut self) {
        let changed = self.listeners.poll();
        let now = Instant::now();
        if now < self.quiet_until {
            return;
        }
        for link in changed {
            debug!(?link, "keyboard reported a settings change");
            self.observe.insert(link, now + NOTICE_DELAY);
        }
    }

    fn process_observe(&mut self) {
        let now = Instant::now();
        let due: Vec<Link> = self
            .observe
            .iter()
            .filter(|&(_, &at)| at <= now)
            .map(|(&l, _)| l)
            .collect();
        for link in due {
            self.observe.remove(&link);
            // A scheduled apply reads the mode anyway.
            if self.pending.contains_key(&link) {
                continue;
            }
            match self.talk(link, None) {
                Ok(status) => (self.on_status)(status),
                Err(error) => debug!(?link, %error, "could not read after a notice"),
            }
        }
    }
}

fn manual_on(link: Link, target: Option<Mode>) -> Result<Status, DeviceError> {
    let api = hid_api()?;
    let mut transport = open(&api, link)?;
    Ok(match target {
        Some(mode) => Status::Applied {
            link,
            outcome: set_mode(&mut transport, mode, false)?,
        },
        None => Status::Observed {
            link,
            mode: read_mode(&mut transport)?,
        },
    })
}

fn is_present(link: Link) -> bool {
    hid_api().is_ok_and(|api| find(&api).iter().any(|f| f.link == link))
}
