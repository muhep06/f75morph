//! Config block over the USB cable's 520-byte feature report.

use std::thread::sleep;
use std::time::Duration;

use f75_protocol::ConfigBlock;
use f75_protocol::wired::{self as proto, REPORT_ID, REPORT_LEN};
use hidapi::HidDevice;

use crate::error::DeviceError;
use crate::transport::Transport;

const RESPONSE_DELAY: Duration = Duration::from_millis(20);
const SETTLE_AFTER_WRITE: Duration = Duration::from_millis(200);

pub struct WiredChannel {
    dev: HidDevice,
}

impl WiredChannel {
    pub fn new(dev: HidDevice) -> Self {
        Self { dev }
    }

    fn read_once(&self) -> Result<ConfigBlock, DeviceError> {
        self.dev.send_feature_report(&proto::read_request())?;
        sleep(RESPONSE_DELAY);
        let mut buf = [0u8; REPORT_LEN];
        buf[0] = REPORT_ID;
        let n = self.dev.get_feature_report(&mut buf)?;
        Ok(proto::parse_read_response(buf.get(..n).unwrap_or(&[]))?)
    }
}

impl Transport for WiredChannel {
    /// A single feature read has no internal redundancy, so two reads must agree.
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError> {
        let first = self.read_once()?;
        let second = self.read_once()?;
        if first != second {
            return Err(DeviceError::UnstableRead);
        }
        Ok(first)
    }

    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError> {
        self.dev.send_feature_report(&proto::write_request(block))?;
        sleep(SETTLE_AFTER_WRITE);
        Ok(())
    }
}
