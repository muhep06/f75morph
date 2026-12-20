#![allow(
    unsafe_code,
    reason = "CM_Register_Notification has no safe wrapper; see SAFETY notes"
)]

use std::ffi::c_void;
use std::sync::mpsc::Sender;

use tracing::warn;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_NOTIFY_ACTION, CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL,
    CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL, CM_NOTIFY_EVENT_DATA, CM_NOTIFY_FILTER,
    CM_NOTIFY_FILTER_0, CM_NOTIFY_FILTER_0_0, CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
    CM_Register_Notification, CM_Unregister_Notification, CR_SUCCESS, HCMNOTIFICATION,
};
use windows_sys::core::GUID;

use super::HotplugEvent;
use crate::discovery::Link;
use crate::error::DeviceError;

const GUID_DEVINTERFACE_HID: GUID = GUID::from_u128(0x4d1e_55b2_f16f_11cf_88cb_0011_1100_0030);

// Symbolic links spell the IDs differently per bus; the BLE form carries a vendor-source prefix.
const LINK_PATTERNS: [(&str, Link); 3] = [
    ("vid_3554&pid_fa09", Link::Receiver),
    ("vid&023554_pid&fa07", Link::Bluetooth),
    ("vid_258a&pid_010c", Link::Wired),
];

fn link_from_symbolic_name(name: &str) -> Option<Link> {
    let lower = name.to_ascii_lowercase();
    LINK_PATTERNS
        .iter()
        .find(|(pattern, _)| lower.contains(pattern))
        .map(|&(_, link)| link)
}

pub struct Registration {
    handle: HCMNOTIFICATION,
    context: *mut Sender<HotplugEvent>,
}

// SAFETY: the handle is only used to unregister, and the context is only read by the OS
// callback; both are valid from any thread.
unsafe impl Send for Registration {}

impl Registration {
    pub fn new(tx: Sender<HotplugEvent>) -> Result<Self, DeviceError> {
        let context = Box::into_raw(Box::new(tx));
        let filter = CM_NOTIFY_FILTER {
            cbSize: u32::try_from(size_of::<CM_NOTIFY_FILTER>()).unwrap_or(u32::MAX),
            Flags: 0,
            FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
            Reserved: 0,
            u: CM_NOTIFY_FILTER_0 {
                DeviceInterface: CM_NOTIFY_FILTER_0_0 {
                    ClassGuid: GUID_DEVINTERFACE_HID,
                },
            },
        };
        let mut handle: HCMNOTIFICATION = std::ptr::null_mut();
        // SAFETY: `filter` and `handle` are valid for the call; `context` stays alive until
        // `Drop`, which unregisters (and thereby waits for running callbacks) before freeing.
        let cr = unsafe {
            CM_Register_Notification(
                &raw const filter,
                context.cast(),
                Some(callback),
                &raw mut handle,
            )
        };
        if cr != CR_SUCCESS {
            // SAFETY: registration failed, so the OS holds no copy of `context`.
            drop(unsafe { Box::from_raw(context) });
            return Err(DeviceError::Watch(format!(
                "CM_Register_Notification failed: {cr}"
            )));
        }
        Ok(Self { handle, context })
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: `handle` came from a successful registration and is unregistered once.
        // Unregistering blocks until in-flight callbacks finish, so freeing `context`
        // afterwards cannot race with the callback.
        unsafe {
            if CM_Unregister_Notification(self.handle) != CR_SUCCESS {
                warn!("CM_Unregister_Notification failed; leaking callback context");
                return;
            }
            drop(Box::from_raw(self.context));
        }
    }
}

unsafe extern "system" fn callback(
    _handle: HCMNOTIFICATION,
    context: *const c_void,
    action: CM_NOTIFY_ACTION,
    data: *const CM_NOTIFY_EVENT_DATA,
    size: u32,
) -> u32 {
    if context.is_null() || data.is_null() {
        return 0;
    }
    // SAFETY: `context` is the `Sender` boxed in `Registration::new`, alive until unregistered.
    let tx = unsafe { &*context.cast::<Sender<HotplugEvent>>() };
    // SAFETY: for device-interface filters the OS passes a CM_NOTIFY_EVENT_DATA of `size`
    // bytes whose SymbolicLink is a NUL-terminated UTF-16 string inside that buffer.
    let name = unsafe { symbolic_link(data, size) };
    let Some(link) = link_from_symbolic_name(&name) else {
        return 0;
    };
    let event = match action {
        CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL => HotplugEvent::Arrived(link),
        CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL => HotplugEvent::Left(link),
        _ => return 0,
    };
    // A closed receiver just means nobody is listening any more.
    let _ = tx.send(event);
    0
}

/// # Safety
/// `data` must point to a device-interface `CM_NOTIFY_EVENT_DATA` of `size` bytes.
unsafe fn symbolic_link(data: *const CM_NOTIFY_EVENT_DATA, size: u32) -> String {
    let base = data.cast::<u8>();
    // SAFETY: guaranteed by the caller; we only compute an in-bounds field address.
    let start = unsafe { (&raw const (*data).u.DeviceInterface.SymbolicLink).cast::<u16>() };
    let offset = (start as usize).saturating_sub(base as usize);
    let max_units = (usize::try_from(size).unwrap_or(0).saturating_sub(offset)) / 2;
    let mut units = Vec::new();
    for i in 0..max_units {
        // SAFETY: `i < max_units` keeps the read inside the `size`-byte buffer.
        let unit = unsafe { start.add(i).read_unaligned() };
        if unit == 0 {
            break;
        }
        units.push(unit);
    }
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_symbolic_links() {
        let receiver =
            r"\\?\HID#VID_3554&PID_FA09&MI_01&Col06#8&1a2b#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        let bt = r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&023554_PID&fa07_REV&0001#9&abc&0&0005#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        let wired =
            r"\\?\HID#VID_258A&PID_010C&MI_01&Col07#7&x#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(link_from_symbolic_name(receiver), Some(Link::Receiver));
        assert_eq!(link_from_symbolic_name(bt), Some(Link::Bluetooth));
        assert_eq!(link_from_symbolic_name(wired), Some(Link::Wired));
        assert_eq!(link_from_symbolic_name(r"\\?\HID#VID_046D&PID_C52B"), None);
    }
}
