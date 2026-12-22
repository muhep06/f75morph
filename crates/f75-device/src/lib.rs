pub mod auto;
pub mod discovery;
pub mod error;
pub mod hotplug;
pub mod mode;
mod notify;
pub mod remap;
pub mod transport;
mod vendor;
mod wired;

pub use discovery::{Found, Link, find, open};
pub use error::DeviceError;
pub use mode::{Outcome, read_mode, set_mode};
pub use transport::Transport;
