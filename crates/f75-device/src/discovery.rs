use std::ffi::CString;

use hidapi::{DeviceInfo, HidApi, HidDevice};
use tracing::debug;

use crate::error::DeviceError;
use crate::transport::Transport;
use crate::vendor::VendorChannel;
use crate::wired::WiredChannel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Link {
    Receiver,
    Bluetooth,
    Wired,
}

struct Known {
    vendor_id: u16,
    product_id: u16,
    usage_page: u16,
    link: Link,
}

const KNOWN: [Known; 3] = [
    Known {
        vendor_id: 0x3554,
        product_id: 0xfa09,
        usage_page: 0xff02,
        link: Link::Receiver,
    },
    Known {
        vendor_id: 0x3554,
        product_id: 0xfa07,
        usage_page: 0xff02,
        link: Link::Bluetooth,
    },
    Known {
        vendor_id: 0x258a,
        product_id: 0x010c,
        usage_page: 0xff00,
        link: Link::Wired,
    },
];

#[derive(Debug, Clone)]
pub struct Found {
    pub link: Link,
    path: CString,
}

/// USB vendor and product ID of each link.
pub(crate) fn keyboard_ids() -> impl Iterator<Item = (u16, u16)> {
    keyboard_links().map(|(vendor, product, _)| (vendor, product))
}

pub(crate) fn keyboard_links() -> impl Iterator<Item = (u16, u16, Link)> {
    KNOWN.iter().map(|k| (k.vendor_id, k.product_id, k.link))
}

fn classify(info: &DeviceInfo) -> Option<Link> {
    KNOWN
        .iter()
        .find(|k| {
            k.vendor_id == info.vendor_id()
                && k.product_id == info.product_id()
                // Some backends report 0 when they cannot read the usage page.
                && (info.usage_page() == k.usage_page || info.usage_page() == 0)
        })
        .map(|k| k.link)
}

/// Windows lists each HID collection separately, so the wired keyboard yields several
/// `0xFF00` candidates; only the one owning feature report 0x06 will answer.
#[must_use]
pub fn find(api: &HidApi) -> Vec<Found> {
    api.device_list()
        .filter_map(|info| {
            classify(info).map(|link| Found {
                link,
                path: info.path().to_owned(),
            })
        })
        .collect()
}

/// macOS opens HID devices exclusively by default, which would lock out the notice
/// listener's second handle on the same collection.
pub fn hid_api() -> Result<HidApi, DeviceError> {
    let api = HidApi::new()?;
    #[cfg(target_os = "macos")]
    api.set_open_exclusive(false);
    Ok(api)
}

/// Raw handles on every vendor collection of `link`.
pub(crate) fn open_vendor(api: &HidApi, link: Link) -> Vec<HidDevice> {
    find(api)
        .into_iter()
        .filter(|f| f.link == link)
        .filter_map(|f| api.open_path(&f.path).ok())
        .collect()
}

pub fn open(api: &HidApi, link: Link) -> Result<Box<dyn Transport>, DeviceError> {
    for found in find(api).into_iter().filter(|f| f.link == link) {
        let dev = api.open_path(&found.path)?;
        let mut transport: Box<dyn Transport> = match link {
            Link::Receiver => Box::new(VendorChannel::new(dev, false)),
            Link::Bluetooth => Box::new(VendorChannel::new(dev, true)),
            Link::Wired => Box::new(WiredChannel::new(dev)),
        };
        match transport.read_mode_chunk() {
            Ok(_) => return Ok(transport),
            Err(err) => debug!(?link, %err, "candidate interface did not answer"),
        }
    }
    Err(DeviceError::NotFound)
}
