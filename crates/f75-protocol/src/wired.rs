//! USB cable transport: one 520-byte feature report `0x06` on usage page `0xFF00`.

use thiserror::Error;

use crate::config_block::{BLOCK_LEN, BlockError, ConfigBlock};

pub const REPORT_ID: u8 = 0x06;
pub const REPORT_LEN: usize = 520;

const OP_READ: u8 = 0x84;
const OP_WRITE: u8 = 0x04;
/// Same command and payload as the wireless notice, in a short input report.
const NOTICE: [u8; 3] = [REPORT_ID, 0x0a, 0x07];
const HEADER_LEN: usize = 8;
#[expect(clippy::cast_possible_truncation, reason = "BLOCK_LEN is 128")]
const BLOCK_LEN_U8: u8 = BLOCK_LEN as u8;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WiredError {
    #[error("response too short: {0} bytes")]
    TooShort(usize),
    #[error("response header does not answer a config read")]
    UnexpectedHeader,
    #[error(transparent)]
    Block(#[from] BlockError),
}

fn header(op: u8) -> [u8; HEADER_LEN] {
    [REPORT_ID, op, 0x00, 0x00, 0x01, 0x00, BLOCK_LEN_U8, 0x00]
}

#[must_use]
pub fn read_request() -> [u8; REPORT_LEN] {
    let mut out = [0u8; REPORT_LEN];
    out[..HEADER_LEN].copy_from_slice(&header(OP_READ));
    out
}

#[must_use]
pub fn write_request(block: &ConfigBlock) -> [u8; REPORT_LEN] {
    let mut out = [0u8; REPORT_LEN];
    out[..HEADER_LEN].copy_from_slice(&header(OP_WRITE));
    out[HEADER_LEN..HEADER_LEN + BLOCK_LEN].copy_from_slice(block.as_bytes());
    out
}

/// `response` is the `GET_FEATURE` buffer that follows a [`read_request`].
pub fn parse_read_response(response: &[u8]) -> Result<ConfigBlock, WiredError> {
    let head = response
        .get(..HEADER_LEN)
        .ok_or(WiredError::TooShort(response.len()))?;
    if head.get(1) != Some(&OP_READ) || head.get(6) != Some(&BLOCK_LEN_U8) {
        return Err(WiredError::UnexpectedHeader);
    }
    let body = response
        .get(HEADER_LEN..HEADER_LEN + BLOCK_LEN)
        .ok_or(WiredError::TooShort(response.len()))?;
    Ok(ConfigBlock::parse(body)?)
}

/// Sent as an input report after an Fn shortcut changed a setting. It carries no values;
/// read the block to learn what changed.
#[must_use]
pub fn is_settings_changed(report: &[u8]) -> bool {
    report.starts_with(&NOTICE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_block::tests::sample_block;

    #[test]
    fn requests_match_known_headers() {
        assert_eq!(&read_request()[..8], &[0x06, 0x84, 0, 0, 0x01, 0, 0x80, 0]);
        let block = ConfigBlock::parse(&sample_block(0)).expect("valid");
        let w = write_request(&block);
        assert_eq!(&w[..8], &[0x06, 0x04, 0, 0, 0x01, 0, 0x80, 0]);
        assert_eq!(&w[8..136], block.as_bytes());
    }

    #[test]
    fn parses_response() {
        let block = ConfigBlock::parse(&sample_block(2)).expect("valid");
        let mut resp = read_request();
        resp[8..136].copy_from_slice(block.as_bytes());
        assert_eq!(parse_read_response(&resp), Ok(block));
    }

    #[test]
    fn recognises_the_change_notice() {
        assert!(is_settings_changed(&[0x06, 0x0a, 0x07, 0, 0x10, 0, 0, 0]));
        assert!(!is_settings_changed(&[0x06, 0x0a, 0x08, 0, 0x10, 0, 0, 0]));
        assert!(!is_settings_changed(&[0x13, 0x0a, 0x07]));
        assert!(!is_settings_changed(&[0x06]));
    }

    #[test]
    fn rejects_wrong_header() {
        let block = ConfigBlock::parse(&sample_block(0)).expect("valid");
        assert_eq!(
            parse_read_response(&write_request(&block)),
            Err(WiredError::UnexpectedHeader)
        );
        assert_eq!(parse_read_response(&[0x06]), Err(WiredError::TooShort(1)));
    }
}
