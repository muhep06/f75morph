use f75_protocol::ConfigBlock;

use crate::error::DeviceError;

pub trait Transport {
    /// Must only return a block that passed the transport's consistency checks.
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError>;

    /// Writes the whole block; callers are responsible for read-modify-write and verify.
    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError>;
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn read_block(&mut self) -> Result<ConfigBlock, DeviceError> {
        (**self).read_block()
    }

    fn write_block(&mut self, block: &ConfigBlock) -> Result<(), DeviceError> {
        (**self).write_block(block)
    }
}
