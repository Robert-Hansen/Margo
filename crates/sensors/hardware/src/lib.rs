//! Temperatures, loads, disks and network, read on every system.
pub mod devices;
pub mod feed;
pub mod graphics;
pub mod telemetry;
#[cfg(not(windows))]
pub mod unix;

pub use feed::*;
pub use margo_platform::*;
