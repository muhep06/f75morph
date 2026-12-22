//! Moving the config block over 20-byte frames: 9 chunks of 14 bytes plus a 2-byte tail.

use thiserror::Error;

use crate::config_block::{
    BLOCK_LEN, BlockError, ConfigBlock, MODE_CHUNK_LEN, MODE_CHUNK_START, ModeChunk, TAIL,
};
use crate::frame::{Command, Frame, FrameError, PAYLOAD_MAX};

pub const CHUNK_COUNT: usize = 10;
const TAIL_INDEX: usize = CHUNK_COUNT - 1;
#[expect(clippy::cast_possible_truncation, reason = "CHUNK_COUNT is 10")]
const CHUNK_COUNT_U8: u8 = CHUNK_COUNT as u8;
#[expect(clippy::cast_possible_truncation, reason = "TAIL_INDEX is 9")]
const TAIL_INDEX_U8: u8 = TAIL_INDEX as u8;
/// The chunk that carries the [`ModeChunk`].
pub const MODE_CHUNK_INDEX: u8 = 1;
const _: () = assert!(
    MODE_CHUNK_START == MODE_CHUNK_INDEX as usize * PAYLOAD_MAX && MODE_CHUNK_LEN == PAYLOAD_MAX
);

const fn chunk_len(index: usize) -> usize {
    if index == TAIL_INDEX {
        TAIL.len()
    } else {
        PAYLOAD_MAX
    }
}

#[must_use]
pub fn read_request() -> Frame {
    // An empty payload always fits, so this cannot fail.
    Frame::new(Command::ReadConfig, 1, 0, &[]).unwrap_or_else(|_| unreachable!())
}

pub fn write_frames(block: &ConfigBlock) -> Result<Vec<Frame>, FrameError> {
    block
        .as_bytes()
        .chunks(PAYLOAD_MAX)
        .zip(0u8..)
        .map(|(payload, index)| Frame::new(Command::WriteConfig, CHUNK_COUNT_U8, index, payload))
        .collect()
}

/// The keyboard applies a write once the tail chunk arrives and keeps every chunk it was
/// not sent, so a mode switch is the mode chunk followed by the tail.
pub fn mode_write_frames(chunk: &ModeChunk) -> Result<[Frame; 2], FrameError> {
    Ok([
        Frame::new(
            Command::WriteConfig,
            CHUNK_COUNT_U8,
            MODE_CHUNK_INDEX,
            chunk.as_bytes(),
        )?,
        Frame::new(Command::WriteConfig, CHUNK_COUNT_U8, TAIL_INDEX_U8, &TAIL)?,
    ])
}

/// The mode chunk, if `frame` is the read reply that carries it.
#[must_use]
pub fn mode_chunk_from(frame: &Frame) -> Option<ModeChunk> {
    let is_reply = frame.command() == Some(Command::ReadConfig)
        && usize::from(frame.count()) == CHUNK_COUNT
        && frame.index() == MODE_CHUNK_INDEX;
    is_reply
        .then(|| ModeChunk::parse(frame.payload()).ok())
        .flatten()
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssembleError {
    #[error("chunk {index} has length {len}, expected {expected}")]
    BadChunkLength {
        index: usize,
        len: usize,
        expected: usize,
    },
    #[error("chunk {0} arrived twice with different contents")]
    Inconsistent(usize),
    #[error("chunks missing: {0:?}")]
    Missing(Vec<usize>),
    #[error(transparent)]
    Block(#[from] BlockError),
}

/// Collects read replies, possibly from several requests. Bluetooth drops replies, so a
/// block is often assembled from more than one request; repeated chunks must agree.
#[derive(Debug, Default)]
pub struct BlockAssembler {
    chunks: [Option<Vec<u8>>; CHUNK_COUNT],
}

impl BlockAssembler {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Ignores frames that are not config-block read replies.
    pub fn accept(&mut self, frame: &Frame) -> Result<(), AssembleError> {
        let index = usize::from(frame.index());
        if frame.command() != Some(Command::ReadConfig) || usize::from(frame.count()) != CHUNK_COUNT
        {
            return Ok(());
        }
        let Some(slot) = self.chunks.get_mut(index) else {
            return Ok(());
        };
        let payload = frame.payload();
        let expected = chunk_len(index);
        if payload.len() != expected {
            return Err(AssembleError::BadChunkLength {
                index,
                len: payload.len(),
                expected,
            });
        }
        match slot {
            Some(seen) if seen.as_slice() != payload => Err(AssembleError::Inconsistent(index)),
            Some(_) => Ok(()),
            None => {
                *slot = Some(payload.to_vec());
                Ok(())
            }
        }
    }

    #[must_use]
    pub fn missing(&self) -> Vec<usize> {
        self.chunks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.is_none().then_some(i))
            .collect()
    }

    /// The tail chunk only carries the constant marker and is the one Bluetooth loses most
    /// often, so `allow_missing_tail` lets the block be completed without it.
    pub fn finish(&self, allow_missing_tail: bool) -> Result<ConfigBlock, AssembleError> {
        let missing = self.missing();
        let tail_only = missing == [TAIL_INDEX];
        if !(missing.is_empty() || tail_only && allow_missing_tail) {
            return Err(AssembleError::Missing(missing));
        }
        let mut bytes = Vec::with_capacity(BLOCK_LEN);
        for chunk in &self.chunks {
            bytes.extend_from_slice(chunk.as_deref().unwrap_or(&TAIL));
        }
        Ok(ConfigBlock::parse(&bytes)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_block::tests::sample_block;
    use crate::frame::Frame;

    fn reply_frames(block: &ConfigBlock) -> Vec<Frame> {
        block
            .as_bytes()
            .chunks(PAYLOAD_MAX)
            .zip(0u8..)
            .map(|(p, i)| Frame::new(Command::ReadConfig, CHUNK_COUNT_U8, i, p).expect("fits"))
            .collect()
    }

    fn block() -> ConfigBlock {
        ConfigBlock::parse(&sample_block(0)).expect("valid")
    }

    #[test]
    fn write_frames_split_like_the_keyboard_expects() {
        let frames = write_frames(&block()).expect("fits");
        assert_eq!(frames.len(), CHUNK_COUNT);
        assert!(frames.iter().take(9).all(|f| f.payload().len() == 14));
        assert_eq!(frames.last().map(Frame::payload), Some(&TAIL[..]));
    }

    #[test]
    fn assembles_out_of_order_and_duplicated_replies() {
        let replies = reply_frames(&block());
        let mut asm = BlockAssembler::new();
        for f in replies.iter().rev().chain(replies.iter()) {
            asm.accept(f).expect("consistent");
        }
        assert_eq!(asm.finish(false), Ok(block()));
    }

    #[test]
    fn missing_tail_is_allowed_only_when_requested() {
        let replies = reply_frames(&block());
        let mut asm = BlockAssembler::new();
        for f in replies.iter().take(9) {
            asm.accept(f).expect("consistent");
        }
        assert_eq!(asm.finish(false), Err(AssembleError::Missing(vec![9])));
        assert_eq!(asm.finish(true), Ok(block()));
    }

    #[test]
    fn missing_data_chunk_is_never_filled_in() {
        let replies = reply_frames(&block());
        let mut asm = BlockAssembler::new();
        for f in replies.iter().filter(|f| f.index() != 3) {
            asm.accept(f).expect("consistent");
        }
        assert_eq!(asm.finish(true), Err(AssembleError::Missing(vec![3])));
    }

    #[test]
    fn mode_write_is_the_mode_chunk_then_the_tail() {
        let block = block();
        let frames = mode_write_frames(&block.mode_chunk()).expect("fits");
        let full = write_frames(&block).expect("fits");
        assert_eq!(frames[0], full[1]);
        assert_eq!(frames[1], full[TAIL_INDEX]);
    }

    #[test]
    fn mode_chunk_comes_only_from_its_read_reply() {
        let replies = reply_frames(&block());
        assert_eq!(mode_chunk_from(&replies[1]), Some(block().mode_chunk()));
        assert_eq!(mode_chunk_from(&replies[2]), None);
        let write = mode_write_frames(&block().mode_chunk()).expect("fits");
        assert_eq!(mode_chunk_from(&write[0]), None);
    }

    #[test]
    fn conflicting_duplicate_is_rejected() {
        let mut asm = BlockAssembler::new();
        let a = Frame::new(Command::ReadConfig, CHUNK_COUNT_U8, 2, &[1; 14]).expect("fits");
        let b = Frame::new(Command::ReadConfig, CHUNK_COUNT_U8, 2, &[2; 14]).expect("fits");
        asm.accept(&a).expect("first copy");
        assert_eq!(asm.accept(&b), Err(AssembleError::Inconsistent(2)));
    }
}
