#![allow(
    unsafe_code,
    reason = "IOKit's registry notifications have no safe wrapper; see SAFETY notes"
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use core_foundation_sys::base::{CFRelease, kCFAllocatorDefault};
use core_foundation_sys::dictionary::{CFDictionarySetValue, CFMutableDictionaryRef};
use core_foundation_sys::number::{CFNumberCreate, kCFNumberSInt32Type};
use core_foundation_sys::runloop::{
    CFRunLoopAddSource, CFRunLoopGetCurrent, CFRunLoopRef, CFRunLoopRunInMode, CFRunLoopSourceRef,
    CFRunLoopStop, kCFRunLoopDefaultMode,
};
use core_foundation_sys::string::{CFStringCreateWithCString, kCFStringEncodingUTF8};

use super::{HotplugEvent, Sink};
use crate::discovery::{self, Link};
use crate::error::DeviceError;

type IoObject = u32;
type IoIterator = u32;
type KernReturn = i32;
type MatchingCallback = unsafe extern "C" fn(*mut c_void, IoIterator);

#[repr(C)]
struct NotificationPort {
    _private: [u8; 0],
}

const KERN_SUCCESS: KernReturn = 0;
/// `kIOMainPortDefault`
const MAIN_PORT_DEFAULT: u32 = 0;
const SERVICE_CLASS: &CStr = c"IOHIDDevice";
const FIRST_MATCH: &CStr = c"IOServiceFirstMatch";
const TERMINATED: &CStr = c"IOServiceTerminate";
/// The run loop wakes this often to see whether the watcher was dropped.
const STOP_CHECK_SECONDS: f64 = 1.0;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IONotificationPortCreate(main_port: u32) -> *mut NotificationPort;
    fn IONotificationPortGetRunLoopSource(port: *mut NotificationPort) -> CFRunLoopSourceRef;
    fn IONotificationPortDestroy(port: *mut NotificationPort);
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceAddMatchingNotification(
        port: *mut NotificationPort,
        notification_type: *const c_char,
        matching: CFMutableDictionaryRef,
        callback: MatchingCallback,
        refcon: *mut c_void,
        iterator: *mut IoIterator,
    ) -> KernReturn;
    fn IOIteratorNext(iterator: IoIterator) -> IoObject;
    fn IOObjectRelease(object: IoObject) -> KernReturn;
}

/// One link shows up as several HID services; it arrives with its first and leaves
/// with its last.
#[derive(Default)]
struct Counts(HashMap<Link, usize>);

impl Counts {
    fn arrived(&mut self, link: Link) -> Option<HotplugEvent> {
        let n = self.0.entry(link).or_default();
        *n += 1;
        (*n == 1).then_some(HotplugEvent::Arrived(link))
    }

    fn left(&mut self, link: Link) -> Option<HotplugEvent> {
        let n = self.0.entry(link).or_default();
        if *n == 0 {
            return None;
        }
        *n -= 1;
        (*n == 0).then_some(HotplugEvent::Left(link))
    }
}

struct Shared {
    sink: Sink,
    counts: RefCell<Counts>,
}

/// Lives on the watcher thread only, like everything the callback touches.
struct Context {
    link: Link,
    arrival: bool,
    shared: Rc<Shared>,
}

impl Context {
    fn record(&self, notify: bool) {
        let mut counts = self.shared.counts.borrow_mut();
        let event = if self.arrival {
            counts.arrived(self.link)
        } else {
            counts.left(self.link)
        };
        drop(counts);
        if let Some(event) = event.filter(|_| notify) {
            (self.shared.sink)(event);
        }
    }
}

struct RunLoop(CFRunLoopRef);

// SAFETY: the run loop is only passed to `CFRunLoopStop`, which may be called from any
// thread.
unsafe impl Send for RunLoop {}
// SAFETY: as above; `RunLoop` has no methods that touch the run loop through `&self`.
unsafe impl Sync for RunLoop {}

pub struct Watcher {
    run_loop: RunLoop,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    pub fn start(sink: Sink) -> Result<Self, DeviceError> {
        let (ready, started) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("f75-hotplug".into())
            .spawn(move || run(sink, &ready, &flag))
            .map_err(|err| DeviceError::Watch(err.to_string()))?;
        match started.recv() {
            Ok(Ok(run_loop)) => Ok(Self {
                run_loop,
                stop,
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => Err(DeviceError::Watch("watcher thread ended".into())),
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // SAFETY: the run loop belongs to a thread that is still joinable, so it is alive;
        // stopping it from another thread is allowed.
        unsafe { CFRunLoopStop(self.run_loop.0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Owns the port, iterators and contexts of the watcher thread; frees them however it ends.
struct Registrations {
    port: *mut NotificationPort,
    iterators: Vec<IoIterator>,
    contexts: Vec<*mut Context>,
}

impl Drop for Registrations {
    fn drop(&mut self) {
        // SAFETY: every iterator came from a successful registration and is released once;
        // destroying the port ends all callbacks, after which no context is referenced.
        unsafe {
            for &iterator in &self.iterators {
                IOObjectRelease(iterator);
            }
            IONotificationPortDestroy(self.port);
            for &context in &self.contexts {
                drop(Box::from_raw(context));
            }
        }
    }
}

fn run(sink: Sink, ready: &Sender<Result<RunLoop, DeviceError>>, stop: &AtomicBool) {
    let registrations = match register(sink) {
        Ok(r) => r,
        Err(err) => {
            let _ = ready.send(Err(err));
            return;
        }
    };
    // SAFETY: plain query of this thread's run loop.
    let run_loop = unsafe { CFRunLoopGetCurrent() };
    if ready.send(Ok(RunLoop(run_loop))).is_err() {
        return;
    }
    while !stop.load(Ordering::Relaxed) {
        // SAFETY: runs this thread's own run loop in the default mode.
        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, STOP_CHECK_SECONDS, 0) };
    }
    drop(registrations);
}

fn register(sink: Sink) -> Result<Registrations, DeviceError> {
    // SAFETY: creates a new port owned by `Registrations`.
    let port = unsafe { IONotificationPortCreate(MAIN_PORT_DEFAULT) };
    if port.is_null() {
        return Err(DeviceError::Watch("IONotificationPortCreate failed".into()));
    }
    let mut registrations = Registrations {
        port,
        iterators: Vec::new(),
        contexts: Vec::new(),
    };
    // SAFETY: the port is valid, and its source joins this thread's run loop.
    unsafe {
        let source = IONotificationPortGetRunLoopSource(port);
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopDefaultMode);
    }
    let shared = Rc::new(Shared {
        sink,
        counts: RefCell::new(Counts::default()),
    });
    for (vendor, product, link) in discovery::keyboard_links() {
        for arrival in [true, false] {
            let context = Box::into_raw(Box::new(Context {
                link,
                arrival,
                shared: Rc::clone(&shared),
            }));
            registrations.contexts.push(context);
            let iterator = add_notification(port, vendor, product, arrival, context)?;
            registrations.iterators.push(iterator);
            // Arms the notification. Services present now are counted without an event,
            // as on Windows: the caller scans once at start.
            // SAFETY: the iterator is valid and the context alive (owned by `registrations`).
            unsafe { drain(iterator, &*context, false) };
        }
    }
    Ok(registrations)
}

fn add_notification(
    port: *mut NotificationPort,
    vendor: u16,
    product: u16,
    arrival: bool,
    context: *mut Context,
) -> Result<IoIterator, DeviceError> {
    // SAFETY: builds a fresh matching dictionary; the call below consumes it.
    let matching = unsafe { matching(vendor, product) }
        .ok_or_else(|| DeviceError::Watch("could not build a matching dictionary".into()))?;
    let kind = if arrival { FIRST_MATCH } else { TERMINATED };
    let mut iterator: IoIterator = 0;
    // SAFETY: `port` is valid, `matching` is consumed by the call, and `context` stays
    // alive until the port is destroyed (see `Registrations`).
    let kr = unsafe {
        IOServiceAddMatchingNotification(
            port,
            kind.as_ptr(),
            matching,
            callback,
            context.cast(),
            &raw mut iterator,
        )
    };
    if kr != KERN_SUCCESS {
        return Err(DeviceError::Watch(format!(
            "IOServiceAddMatchingNotification failed: {kr:#x}"
        )));
    }
    Ok(iterator)
}

/// # Safety
/// Returns an owned dictionary the caller must consume or release.
unsafe fn matching(vendor: u16, product: u16) -> Option<CFMutableDictionaryRef> {
    // SAFETY: `SERVICE_CLASS` is a NUL-terminated class name.
    let dict = unsafe { IOServiceMatching(SERVICE_CLASS.as_ptr()) };
    if dict.is_null() {
        return None;
    }
    // SAFETY: `dict` is a valid mutable dictionary we own.
    let ok =
        unsafe { set_number(dict, c"VendorID", vendor) && set_number(dict, c"ProductID", product) };
    if !ok {
        // SAFETY: we own `dict` and nobody else holds it.
        unsafe { CFRelease(dict.cast()) };
        return None;
    }
    Some(dict)
}

/// # Safety
/// `dict` must be a valid mutable dictionary.
unsafe fn set_number(dict: CFMutableDictionaryRef, key: &CStr, value: u16) -> bool {
    let value = i32::from(value);
    // SAFETY: `key` is NUL-terminated and `value` outlives the call that copies it.
    let (key, number) = unsafe {
        (
            CFStringCreateWithCString(kCFAllocatorDefault, key.as_ptr(), kCFStringEncodingUTF8),
            CFNumberCreate(
                kCFAllocatorDefault,
                kCFNumberSInt32Type,
                (&raw const value).cast(),
            ),
        )
    };
    let ok = !key.is_null() && !number.is_null();
    // SAFETY: the dictionary retains what it stores, so our references are released after.
    unsafe {
        if ok {
            CFDictionarySetValue(dict, key.cast(), number.cast());
        }
        if !key.is_null() {
            CFRelease(key.cast());
        }
        if !number.is_null() {
            CFRelease(number.cast());
        }
    }
    ok
}

unsafe extern "C" fn callback(refcon: *mut c_void, iterator: IoIterator) {
    if refcon.is_null() {
        return;
    }
    // SAFETY: `refcon` is a `Context` owned by `Registrations`, alive while the port is.
    unsafe { drain(iterator, &*refcon.cast::<Context>(), true) };
}

/// # Safety
/// `iterator` must be a valid notification iterator.
unsafe fn drain(iterator: IoIterator, context: &Context, notify: bool) {
    loop {
        // SAFETY: guaranteed by the caller.
        let service = unsafe { IOIteratorNext(iterator) };
        if service == 0 {
            break;
        }
        // SAFETY: `IOIteratorNext` returned an owned reference.
        unsafe { IOObjectRelease(service) };
        context.record(notify);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_arrives_with_its_first_service_and_leaves_with_its_last() {
        let mut counts = Counts::default();
        assert_eq!(
            counts.arrived(Link::Bluetooth),
            Some(HotplugEvent::Arrived(Link::Bluetooth))
        );
        assert_eq!(counts.arrived(Link::Bluetooth), None);
        assert_eq!(counts.left(Link::Bluetooth), None);
        assert_eq!(
            counts.left(Link::Bluetooth),
            Some(HotplugEvent::Left(Link::Bluetooth))
        );
    }

    #[test]
    fn a_removal_never_counted_is_ignored() {
        let mut counts = Counts::default();
        assert_eq!(counts.left(Link::Wired), None);
        assert_eq!(
            counts.arrived(Link::Wired),
            Some(HotplugEvent::Arrived(Link::Wired))
        );
    }
}
