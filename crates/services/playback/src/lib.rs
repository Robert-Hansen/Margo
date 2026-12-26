//! Videos, the player of the system, and restarting after a crash.
pub mod guard;
pub mod music;
pub mod playback;

pub use margo_platform::*;

use std::{
    fs,
    time::{Duration, Instant},
};
