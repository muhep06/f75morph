use f75_protocol::BlockError;
use f75_protocol::chunks::AssembleError;
use f75_protocol::frame::FrameError;
use f75_protocol::wired::WiredError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeviceError {
    #[error("no AULA F75 found")]
    NotFound,
    #[error("HID error: {0}")]
    Hid(#[from] hidapi::HidError),
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error(transparent)]
    Assemble(#[from] AssembleError),
    #[error(transparent)]
    Wired(#[from] WiredError),
    #[error(transparent)]
    Block(#[from] BlockError),
    #[error("two reads of the settings block differed; nothing written")]
    UnstableRead,
    #[error("keyboard did not acknowledge chunk {index}; chunks before it were written")]
    NoEcho { index: u8 },
    #[error("keyboard echoed chunk {index} with different bytes")]
    EchoMismatch { index: u8 },
    #[error("verification failed: bytes {0:?} differ from what was written")]
    VerifyFailed(Vec<usize>),
    #[error("device watcher: {0}")]
    Watch(String),
}
