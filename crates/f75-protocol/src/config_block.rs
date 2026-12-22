//! The keyboard's 128-byte settings block. Only the mode and connection bytes are
//! interpreted; all other bytes are carried through unchanged.

use thiserror::Error;

pub const BLOCK_LEN: usize = 128;
pub const TAIL: [u8; 2] = [0x5a, 0xa5];

const MODE_OFFSET: usize = 27;
const CONNECTION_OFFSET: usize = 14;
/// Where the mode chunk sits in the block.
pub const MODE_CHUNK_START: usize = CONNECTION_OFFSET;
pub const MODE_CHUNK_LEN: usize = 14;
const MODE_IN_CHUNK: usize = MODE_OFFSET - MODE_CHUNK_START;
const MODE_WINDOWS: u8 = 0x00;
const MODE_ANDROID: u8 = 0x01;
const MODE_MAC: u8 = 0x02;

/// Same setting as Fn+W / Fn+E / Fn+Q.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Windows,
    Mac,
    Android,
}

impl Mode {
    const fn byte(self) -> u8 {
        match self {
            Self::Windows => MODE_WINDOWS,
            Self::Mac => MODE_MAC,
            Self::Android => MODE_ANDROID,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Wired,
    Receiver,
    Bluetooth,
    Unknown(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BlockError {
    #[error("config block must be {BLOCK_LEN} bytes, got {0}")]
    WrongLength(usize),
    #[error("mode chunk must be {MODE_CHUNK_LEN} bytes, got {0}")]
    WrongChunkLength(usize),
    #[error("config block tail marker missing")]
    BadTail,
    #[error("unknown mode byte {0:#04x}; refusing to modify the block")]
    UnknownMode(u8),
}

/// Bytes 14 to 27 of the block. They hold both the connection and the mode byte, so a
/// mode switch needs only this part, which also travels as a single wireless chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeChunk([u8; MODE_CHUNK_LEN]);

impl ModeChunk {
    pub fn parse(bytes: &[u8]) -> Result<Self, BlockError> {
        bytes
            .try_into()
            .map(Self)
            .map_err(|_| BlockError::WrongChunkLength(bytes.len()))
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; MODE_CHUNK_LEN] {
        &self.0
    }

    #[must_use]
    pub const fn mode_byte(&self) -> u8 {
        self.0[MODE_IN_CHUNK]
    }

    #[must_use]
    pub const fn mode(&self) -> Option<Mode> {
        match self.mode_byte() {
            MODE_WINDOWS => Some(Mode::Windows),
            MODE_ANDROID => Some(Mode::Android),
            MODE_MAC => Some(Mode::Mac),
            _ => None,
        }
    }

    #[must_use]
    pub const fn connection(&self) -> Connection {
        match self.0[0] {
            0x00 => Connection::Wired,
            0x01 => Connection::Receiver,
            0x02 => Connection::Bluetooth,
            other => Connection::Unknown(other),
        }
    }

    /// Refuses to touch a chunk whose current mode byte is unidentified.
    pub fn with_mode(&self, mode: Mode) -> Result<Self, BlockError> {
        if self.mode().is_none() {
            return Err(BlockError::UnknownMode(self.mode_byte()));
        }
        let mut next = self.0;
        next[MODE_IN_CHUNK] = mode.byte();
        Ok(Self(next))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigBlock([u8; BLOCK_LEN]);

impl ConfigBlock {
    pub fn parse(bytes: &[u8]) -> Result<Self, BlockError> {
        let raw: [u8; BLOCK_LEN] = bytes
            .try_into()
            .map_err(|_| BlockError::WrongLength(bytes.len()))?;
        if !raw.ends_with(&TAIL) {
            return Err(BlockError::BadTail);
        }
        Ok(Self(raw))
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; BLOCK_LEN] {
        &self.0
    }

    #[must_use]
    pub fn mode_chunk(&self) -> ModeChunk {
        let mut chunk = [0u8; MODE_CHUNK_LEN];
        chunk.copy_from_slice(&self.0[MODE_CHUNK_START..MODE_CHUNK_START + MODE_CHUNK_LEN]);
        ModeChunk(chunk)
    }

    #[must_use]
    pub fn with_mode_chunk(&self, chunk: &ModeChunk) -> Self {
        let mut next = self.0;
        next[MODE_CHUNK_START..MODE_CHUNK_START + MODE_CHUNK_LEN].copy_from_slice(&chunk.0);
        Self(next)
    }

    #[must_use]
    pub fn mode_byte(&self) -> u8 {
        self.mode_chunk().mode_byte()
    }

    #[must_use]
    pub fn mode(&self) -> Option<Mode> {
        self.mode_chunk().mode()
    }

    #[must_use]
    pub fn connection(&self) -> Connection {
        self.mode_chunk().connection()
    }

    /// Refuses to touch a block whose current mode byte is unidentified.
    pub fn with_mode(&self, mode: Mode) -> Result<Self, BlockError> {
        Ok(self.with_mode_chunk(&self.mode_chunk().with_mode(mode)?))
    }

    #[must_use]
    pub fn differing_offsets(&self, other: &Self) -> Vec<usize> {
        self.0
            .iter()
            .zip(other.0.iter())
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i))
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use proptest::prelude::*;

    use super::*;

    pub(crate) fn sample_block(mode_byte: u8) -> [u8; BLOCK_LEN] {
        let mut b = [0u8; BLOCK_LEN];
        b[CONNECTION_OFFSET] = 0x01;
        b[MODE_OFFSET] = mode_byte;
        b[10] = 0x0c;
        b[BLOCK_LEN - TAIL.len()..].copy_from_slice(&TAIL);
        b
    }

    #[test]
    fn reads_mode_and_connection() {
        let block = ConfigBlock::parse(&sample_block(0x02)).expect("valid");
        assert_eq!(block.mode(), Some(Mode::Mac));
        assert_eq!(block.connection(), Connection::Receiver);
    }

    #[test]
    fn with_mode_changes_only_the_mode_byte() {
        let block = ConfigBlock::parse(&sample_block(0x00)).expect("valid");
        let mac = block.with_mode(Mode::Mac).expect("known mode");
        assert_eq!(block.differing_offsets(&mac), vec![MODE_OFFSET]);
        assert_eq!(mac.mode(), Some(Mode::Mac));
    }

    #[test]
    fn refuses_unknown_mode() {
        let block = ConfigBlock::parse(&sample_block(0x07)).expect("valid");
        assert_eq!(block.mode(), None);
        assert_eq!(
            block.with_mode(Mode::Mac),
            Err(BlockError::UnknownMode(0x07))
        );
    }

    #[test]
    fn android_mode_is_recognised() {
        let block = ConfigBlock::parse(&sample_block(0x01)).expect("valid");
        assert_eq!(block.mode(), Some(Mode::Android));
        let win = block.with_mode(Mode::Windows).expect("known mode");
        assert_eq!(win.mode_byte(), 0x00);
    }

    #[test]
    fn rejects_bad_tail_and_length() {
        let mut raw = sample_block(0);
        raw[BLOCK_LEN - 1] = 0;
        assert_eq!(ConfigBlock::parse(&raw), Err(BlockError::BadTail));
        assert_eq!(
            ConfigBlock::parse(&raw[..10]),
            Err(BlockError::WrongLength(10))
        );
    }

    #[test]
    fn mode_chunk_is_bytes_14_to_27() {
        let block = ConfigBlock::parse(&sample_block(0x02)).expect("valid");
        let chunk = block.mode_chunk();
        assert_eq!(chunk.as_bytes()[..], block.as_bytes()[14..28]);
        assert_eq!(chunk.mode(), Some(Mode::Mac));
        assert_eq!(chunk.connection(), Connection::Receiver);
    }

    #[test]
    fn with_mode_chunk_replaces_only_its_bytes() {
        let block = ConfigBlock::parse(&sample_block(0x00)).expect("valid");
        let chunk = block.mode_chunk().with_mode(Mode::Mac).expect("known mode");
        let next = block.with_mode_chunk(&chunk);
        assert_eq!(block.differing_offsets(&next), vec![MODE_OFFSET]);
    }

    #[test]
    fn mode_chunk_rejects_wrong_length() {
        assert_eq!(
            ModeChunk::parse(&[0; 13]),
            Err(BlockError::WrongChunkLength(13))
        );
    }

    proptest! {
        #[test]
        fn parse_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
            let _ = ConfigBlock::parse(&bytes);
        }
    }
}
