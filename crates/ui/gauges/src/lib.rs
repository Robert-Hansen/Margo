//! Dials, clocks and the mixer.
pub mod dashboard;
pub mod extras;
pub mod faces;
pub mod layout;
pub mod lookup;
pub use margo_ui_instruments::music;
pub mod themes;
pub mod work;

pub use margo_ui_instruments::*;

use chrono::Local;
use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::group;
use controls::muted;
use controls::setting;
use rune::{Color, El, col, el, oklcha, row, text};
use rune_kit::Kit;
use std::time::{Duration, Instant};
