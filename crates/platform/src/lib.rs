pub mod clipboard;
pub mod folder;
pub mod front;
pub mod identify;
pub mod input;
pub mod instance;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod names;
pub mod platform;
pub mod profiles;
pub mod shows;
pub mod telemetry;
#[cfg(not(windows))]
pub mod unix;
pub mod voice;
pub mod window_memory;
#[cfg(target_os = "linux")]
pub mod x11;

pub use margo_kinds as kinds;
pub use margo_language::{self as language, dates::Written, decimal, id, t};
pub use names::*;

use std::{fs, time::Instant};
