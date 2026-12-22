//! Byte-level protocol for the AULA F75 settings block. No I/O; see `docs/protocol.md`.

pub mod chunks;
pub mod config_block;
pub mod frame;
pub mod wired;

pub use config_block::{BlockError, ConfigBlock, Connection, Mode, ModeChunk};
