//! News, pull requests and stocks.
pub mod connections;
pub mod work;

pub use margo_ui_calendar::*;

use chrono::Local;
use controls::Feedback;
use controls::muted;
use controls::setting;
use rune::{El, col, el, row};
use rune_kit::Kit;
use std::time::Instant;
