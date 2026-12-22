use f75_protocol::{ConfigBlock, ModeChunk};

use crate::error::DeviceError;

pub trait Transport {
    /// Must only return a block that passed the transport's consistency checks.
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError>;

    /// Writes the whole block; callers are responsible for read-modify-write and verify.
    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError>;

    /// Links that can move the mode chunk alone override this; it is all a mode switch
    /// needs, and lossy links deliver it far more reliably than the whole block.
    fn read_mode_chunk(&mut self) -> Result<ModeChunk, DeviceError> {
        Ok(self.read_block()?.mode_chunk())
    }

    /// Writes `chunk` into the block and leaves every other byte as it is.
    fn write_mode_chunk(&mut self, chunk: &ModeChunk) -> Result<(), DeviceError> {
        let block = self.read_block()?;
        self.write_block(&block.with_mode_chunk(chunk))
    }
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError> {
        (**self).read_block()
    }

    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError> {
        (**self).write_block(block)
    }

    fn read_mode_chunk(&mut self) -> Result<ModeChunk, DeviceError> {
        (**self).read_mode_chunk()
    }

    fn write_mode_chunk(&mut self, chunk: &ModeChunk) -> Result<(), DeviceError> {
        (**self).write_mode_chunk(chunk)
    }
}
