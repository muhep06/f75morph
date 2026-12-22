//! Config block over 20-byte frames (2.4G receiver and Bluetooth).

use std::thread::sleep;
use std::time::{Duration, Instant};

use f75_protocol::ConfigBlock;
use f75_protocol::chunks::{self, BlockAssembler};
use f75_protocol::frame::{Command, FRAME_LEN, Frame, REPORT_ID};
use hidapi::HidDevice;
use tracing::debug;

use crate::error::DeviceError;
use crate::transport::Transport;

const READ_ATTEMPTS: usize = 12;
const REPLY_WINDOW: Duration = Duration::from_millis(600);
const ECHO_WINDOW: Duration = Duration::from_millis(400);
const WRITE_ATTEMPTS: usize = 4;
// Short gaps keep the wireless link free for key reports while we transfer.
const CHUNK_GAP: Duration = Duration::from_millis(20);
const SETTLE_AFTER_WRITE: Duration = Duration::from_millis(400);

pub struct VendorChannel {
    dev: HidDevice,
    /// Bluetooth reliably loses the constant tail chunk.
    allow_missing_tail: bool,
}

impl VendorChannel {
    pub fn new(dev: HidDevice, allow_missing_tail: bool) -> Self {
        Self {
            dev,
            allow_missing_tail,
        }
    }

    fn drain(&self) -> Result<(), DeviceError> {
        let mut buf = [0u8; 64];
        while self.dev.read_timeout(&mut buf, 0)? > 0 {}
        Ok(())
    }

    fn next_frame(&self, deadline: Instant) -> Result<Option<Frame>, DeviceError> {
        let mut buf = [0u8; 64];
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            let wait = i32::try_from(left.as_millis()).unwrap_or(i32::MAX);
            let n = self.dev.read_timeout(&mut buf, wait)?;
            if n == 0 {
                break;
            }
            match Frame::decode(buf.get(..n).unwrap_or(&[])) {
                Ok(frame) => return Ok(Some(frame)),
                // On macOS the keyboard's own key reports arrive on this handle too;
                // they must leave no trace, not even their timing.
                Err(err) if buf.first() == Some(&REPORT_ID) => {
                    debug!(%err, "ignoring undecodable report");
                }
                Err(_) => {}
            }
        }
        Ok(None)
    }

    /// `SET_REPORT(Output)` is the request path verified on real hardware; plain interrupt
    /// writes were never confirmed to work.
    fn send(&self, bytes: &[u8; FRAME_LEN]) -> Result<(), DeviceError> {
        self.dev.send_output_report(bytes)?;
        Ok(())
    }

    fn write_chunk(&self, frame: &Frame) -> Result<bool, DeviceError> {
        let bytes = frame.encode();
        for _ in 0..WRITE_ATTEMPTS {
            self.drain()?;
            self.send(&bytes)?;
            let deadline = Instant::now() + ECHO_WINDOW;
            while let Some(reply) = self.next_frame(deadline)? {
                if reply.command() == Some(Command::WriteConfig) && reply.index() == frame.index() {
                    if reply.encode() != bytes {
                        return Err(DeviceError::EchoMismatch {
                            index: frame.index(),
                        });
                    }
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

impl Transport for VendorChannel {
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError> {
        let request = chunks::read_request().encode();
        let mut asm = BlockAssembler::new();
        // Drain once only: on Bluetooth, chunks of an earlier attempt often arrive late and
        // are exactly the ones still missing.
        self.drain()?;
        for attempt in 0..READ_ATTEMPTS {
            self.send(&request)?;
            let deadline = Instant::now() + REPLY_WINDOW;
            while let Some(frame) = self.next_frame(deadline)? {
                asm.accept(&frame)?;
                if asm.missing().is_empty() {
                    break;
                }
            }
            let missing = asm.missing();
            debug!(attempt, ?missing, "config read");
            if missing.is_empty()
                || (self.allow_missing_tail && missing == [chunks::CHUNK_COUNT - 1])
            {
                break;
            }
            sleep(CHUNK_GAP * 5);
        }
        Ok(asm.finish(self.allow_missing_tail)?)
    }

    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError> {
        let frames = chunks::write_frames(block)?;
        let tail_index = frames.len().saturating_sub(1);
        for (i, frame) in frames.iter().enumerate() {
            // The tail echo is often lost on Bluetooth; the verify read catches real failures.
            let tolerated = i == tail_index && self.allow_missing_tail;
            if !(self.write_chunk(frame)? || tolerated) {
                return Err(DeviceError::NoEcho {
                    index: frame.index(),
                });
            }
            sleep(CHUNK_GAP);
        }
        sleep(SETTLE_AFTER_WRITE);
        Ok(())
    }
}
