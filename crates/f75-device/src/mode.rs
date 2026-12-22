use f75_protocol::config_block::MODE_CHUNK_START;
use f75_protocol::{BlockError, Mode, ModeChunk};
use tracing::info;

use crate::error::DeviceError;
use crate::transport::Transport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    AlreadySet(Mode),
    Changed { from: Mode, to: Mode },
    WouldChange { from: Mode, to: Mode },
}

pub fn read_mode(transport: &mut impl Transport) -> Result<Option<Mode>, DeviceError> {
    Ok(transport.read_mode_chunk()?.mode())
}

/// Read, change only the mode byte, write, read back; only the mode chunk is moved.
/// Writes nothing if the mode already matches, the current mode byte is unidentified, or
/// `dry_run` is set.
pub fn set_mode(
    transport: &mut impl Transport,
    target: Mode,
    dry_run: bool,
) -> Result<Outcome, DeviceError> {
    let current = transport.read_mode_chunk()?;
    let from = current
        .mode()
        .ok_or(BlockError::UnknownMode(current.mode_byte()))?;
    if from == target {
        return Ok(Outcome::AlreadySet(from));
    }
    let next = current.with_mode(target)?;
    if dry_run {
        return Ok(Outcome::WouldChange { from, to: target });
    }
    transport.write_mode_chunk(&next)?;
    let after = read_back(transport)?;
    let diff: Vec<usize> = after
        .as_bytes()
        .iter()
        .zip(next.as_bytes())
        .enumerate()
        .filter_map(|(i, (a, b))| (a != b).then_some(MODE_CHUNK_START + i))
        .collect();
    if !diff.is_empty() {
        return Err(DeviceError::VerifyFailed(diff));
    }
    info!(?from, to = ?target, "mode changed");
    Ok(Outcome::Changed { from, to: target })
}

const VERIFY_ATTEMPTS: usize = 3;

/// The write already happened, so a lossy link must not turn it into a reported failure.
fn read_back(transport: &mut impl Transport) -> Result<ModeChunk, DeviceError> {
    let mut last = transport.read_mode_chunk();
    for _ in 1..VERIFY_ATTEMPTS {
        if last.is_ok() {
            break;
        }
        last = transport.read_mode_chunk();
    }
    last
}

#[cfg(test)]
mod tests {
    use f75_protocol::ConfigBlock;
    use f75_protocol::config_block::{BLOCK_LEN, TAIL};

    use super::*;

    struct Mock {
        stored: [u8; BLOCK_LEN],
        writes: usize,
        corrupt_on_write: bool,
    }

    impl Mock {
        fn with_mode_byte(mode: u8) -> Self {
            let mut stored = [0u8; BLOCK_LEN];
            stored[27] = mode;
            stored[100] = 0x33;
            stored[BLOCK_LEN - 2..].copy_from_slice(&TAIL);
            Self {
                stored,
                writes: 0,
                corrupt_on_write: false,
            }
        }
    }

    impl Transport for Mock {
        fn read_block(&mut self) -> Result<ConfigBlock, DeviceError> {
            Ok(ConfigBlock::parse(&self.stored)?)
        }

        fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError> {
            self.writes += 1;
            self.stored = *block.as_bytes();
            if self.corrupt_on_write {
                self.stored[20] ^= 0xff;
            }
            Ok(())
        }
    }

    #[test]
    fn changes_only_the_mode_byte() {
        let mut dev = Mock::with_mode_byte(0x00);
        let before = dev.stored;
        assert_eq!(
            set_mode(&mut dev, Mode::Mac, false).expect("ok"),
            Outcome::Changed {
                from: Mode::Windows,
                to: Mode::Mac
            }
        );
        let changed: Vec<usize> = (0..BLOCK_LEN)
            .filter(|&i| before[i] != dev.stored[i])
            .collect();
        assert_eq!(changed, vec![27]);
    }

    #[test]
    fn skips_write_when_already_set() {
        let mut dev = Mock::with_mode_byte(0x02);
        assert_eq!(
            set_mode(&mut dev, Mode::Mac, false).expect("ok"),
            Outcome::AlreadySet(Mode::Mac)
        );
        assert_eq!(dev.writes, 0);
    }

    #[test]
    fn dry_run_never_writes() {
        let mut dev = Mock::with_mode_byte(0x00);
        assert_eq!(
            set_mode(&mut dev, Mode::Mac, true).expect("ok"),
            Outcome::WouldChange {
                from: Mode::Windows,
                to: Mode::Mac
            }
        );
        assert_eq!(dev.writes, 0);
    }

    #[test]
    fn unknown_mode_is_left_alone() {
        let mut dev = Mock::with_mode_byte(0x07);
        assert!(matches!(
            set_mode(&mut dev, Mode::Mac, false),
            Err(DeviceError::Block(BlockError::UnknownMode(0x07)))
        ));
        assert_eq!(dev.writes, 0);
    }

    #[test]
    fn reports_failed_verification() {
        let mut dev = Mock::with_mode_byte(0x00);
        dev.corrupt_on_write = true;
        assert!(matches!(
            set_mode(&mut dev, Mode::Mac, false),
            Err(DeviceError::VerifyFailed(d)) if d == vec![20]
        ));
    }
}
