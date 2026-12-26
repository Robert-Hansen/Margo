//! Pictures and videos.
pub mod extras;
pub mod layout;
pub mod playback;

pub use margo_ui_gauges::*;

use chrono::Local;
use controls::Feedback;
use controls::body;
use controls::muted;
use controls::setting;
use rune::{Color, El, Tx, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
#[cfg(debug_assertions)]
use std::fs;
use std::time::{Duration, Instant};
