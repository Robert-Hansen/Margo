//! What widgets hold: pictures, videos, and what they fetch from the web.
pub mod extras;
pub mod playback;
pub mod work;

pub use margo_layout::*;

use chrono::Local;
use rune::{El, el};
use std::{
    fs,
    time::{Duration, Instant},
};
