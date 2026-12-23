//! 20-byte vendor frames on usage page `0xFF02` (2.4G receiver and Bluetooth).

use thiserror::Error;

pub const REPORT_ID: u8 = 0x13;
pub const FRAME_LEN: usize = 20;
pub const PAYLOAD_MAX: usize = 14;

const HEADER_LEN: usize = 5;
const CHECKSUM_INDEX: usize = FRAME_LEN - 1;
/// First payload byte of the `Notify` frame sent after an Fn shortcut changed a setting.
const SETTINGS_CHANGED: u8 = 0x07;
/// Sent by the receiver when the keyboard joins (`01`) or leaves (`00`) it.
const KEYBOARD_LINK: u8 = 0x02;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    ReadConfig,
    /// The keyboard echoes every write frame back unchanged.
    WriteConfig,
    /// Sent by the keyboard on its own, e.g. after an Fn shortcut.
    Notify,
}

impl Command {
    #[must_use]
    pub const fn byte(self) -> u8 {
        match self {
            Self::ReadConfig => 0x44,
            Self::WriteConfig => 0x04,
            Self::Notify => 0x0a,
        }
    }

    #[must_use]
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x44 => Some(Self::ReadConfig),
            0x04 => Some(Self::WriteConfig),
            0x0a => Some(Self::Notify),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FrameError {
    #[error("payload of {0} bytes exceeds the {PAYLOAD_MAX}-byte frame limit")]
    PayloadTooLong(usize),
    #[error("frame too short: {0} bytes")]
    TooShort(usize),
    #[error("unexpected report id {0:#04x}")]
    WrongReportId(u8),
    #[error("invalid payload length {0}")]
    BadLength(u8),
    #[error("checksum mismatch: expected {expected:#04x}, found {found:#04x}")]
    BadChecksum { expected: u8, found: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    command: u8,
    count: u8,
    index: u8,
    len: u8,
    payload: [u8; PAYLOAD_MAX],
}

impl Frame {
    pub fn new(command: Command, count: u8, index: u8, payload: &[u8]) -> Result<Self, FrameError> {
        let too_long = FrameError::PayloadTooLong(payload.len());
        let len = u8::try_from(payload.len()).map_err(|_| too_long.clone())?;
        let mut buf = [0u8; PAYLOAD_MAX];
        buf.get_mut(..payload.len())
            .ok_or(too_long)?
            .copy_from_slice(payload);
        Ok(Self {
            command: command.byte(),
            count,
            index,
            len,
            payload: buf,
        })
    }

    /// `bytes` must start with the report ID.
    pub fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let raw: &[u8; FRAME_LEN] = bytes
            .get(..FRAME_LEN)
            .and_then(|s| s.try_into().ok())
            .ok_or(FrameError::TooShort(bytes.len()))?;
        let [report_id, command, count, index, len, ..] = *raw;
        if report_id != REPORT_ID {
            return Err(FrameError::WrongReportId(report_id));
        }
        if usize::from(len) > PAYLOAD_MAX {
            return Err(FrameError::BadLength(len));
        }
        let expected = checksum(raw);
        let found = raw[CHECKSUM_INDEX];
        if expected != found {
            return Err(FrameError::BadChecksum { expected, found });
        }
        let mut payload = [0u8; PAYLOAD_MAX];
        payload.copy_from_slice(&raw[HEADER_LEN..CHECKSUM_INDEX]);
        Ok(Self {
            command,
            count,
            index,
            len,
            payload,
        })
    }

    #[must_use]
    pub fn encode(&self) -> [u8; FRAME_LEN] {
        let mut out = [0u8; FRAME_LEN];
        out[..HEADER_LEN].copy_from_slice(&[
            REPORT_ID,
            self.command,
            self.count,
            self.index,
            self.len,
        ]);
        out[HEADER_LEN..CHECKSUM_INDEX].copy_from_slice(&self.payload);
        out[CHECKSUM_INDEX] = checksum(&out);
        out
    }

    #[must_use]
    pub const fn command(&self) -> Option<Command> {
        Command::from_byte(self.command)
    }

    #[must_use]
    pub const fn count(&self) -> u8 {
        self.count
    }

    #[must_use]
    pub const fn index(&self) -> u8 {
        self.index
    }

    #[must_use]
    pub fn payload(&self) -> &[u8] {
        self.payload.get(..usize::from(self.len)).unwrap_or(&[])
    }

    /// The notice carries no values; read the settings block to learn what changed.
    #[must_use]
    pub fn is_settings_changed(&self) -> bool {
        self.command() == Some(Command::Notify) && self.payload().first() == Some(&SETTINGS_CHANGED)
    }

    /// `Some(true)` when the receiver says the keyboard joined it, `Some(false)` when it left.
    #[must_use]
    pub fn keyboard_linked(&self) -> Option<bool> {
        if self.command() != Some(Command::Notify) {
            return None;
        }
        match self.payload() {
            [KEYBOARD_LINK, state, ..] => Some(*state != 0),
            _ => None,
        }
    }
}

fn checksum(frame: &[u8; FRAME_LEN]) -> u8 {
    frame[..CHECKSUM_INDEX]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn read_request_matches_known_bytes() {
        let bytes = Frame::new(Command::ReadConfig, 1, 0, &[])
            .expect("valid frame")
            .encode();
        assert_eq!(&bytes[..5], &[0x13, 0x44, 0x01, 0x00, 0x00]);
        assert_eq!(bytes[19], 0x58);
    }

    #[test]
    fn round_trip() {
        let f = Frame::new(Command::WriteConfig, 10, 3, &[1, 2, 3]).expect("valid frame");
        let decoded = Frame::decode(&f.encode()).expect("decodes");
        assert_eq!(decoded, f);
        assert_eq!(decoded.payload(), &[1, 2, 3]);
    }

    #[test]
    fn recognises_settings_changed_notice() {
        let mut bytes = [0u8; FRAME_LEN];
        bytes[..6].copy_from_slice(&[0x13, 0x0a, 0x01, 0x00, 0x04, 0x07]);
        bytes[19] = 0x29;
        let frame = Frame::decode(&bytes).expect("captured frame decodes");
        assert!(frame.is_settings_changed());
        let reply = Frame::new(Command::ReadConfig, 1, 0, &[0x07]).expect("valid");
        assert!(!reply.is_settings_changed());
    }

    #[test]
    fn rejects_long_payload() {
        assert_eq!(
            Frame::new(Command::WriteConfig, 1, 0, &[0; 15]),
            Err(FrameError::PayloadTooLong(15))
        );
    }

    #[test]
    fn rejects_bad_checksum() {
        let mut bytes = Frame::new(Command::ReadConfig, 1, 0, &[])
            .expect("valid")
            .encode();
        bytes[19] ^= 0xff;
        assert!(matches!(
            Frame::decode(&bytes),
            Err(FrameError::BadChecksum { .. })
        ));
    }

    proptest! {
        #[test]
        fn decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..40)) {
            let _ = Frame::decode(&bytes);
        }
    }

    fn notice(payload: &[u8]) -> Frame {
        let mut bytes = [0u8; FRAME_LEN];
        bytes[..5].copy_from_slice(&[0x13, 0x0a, 0x01, 0x00, 0x04]);
        bytes[5..5 + payload.len()].copy_from_slice(payload);
        bytes[CHECKSUM_INDEX] = checksum(&bytes);
        Frame::decode(&bytes).expect("valid frame")
    }

    #[test]
    fn the_receiver_reports_the_keyboard_joining_and_leaving() {
        assert_eq!(notice(&[0x02, 0x01]).keyboard_linked(), Some(true));
        assert_eq!(notice(&[0x02, 0x00]).keyboard_linked(), Some(false));
        assert_eq!(notice(&[0x05, 0x5a, 0x01]).keyboard_linked(), None);
        assert!(!notice(&[0x02, 0x01]).is_settings_changed());
    }
}
