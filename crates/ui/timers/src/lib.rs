//! Timers, alarms and the focus timer.
pub mod layout;
pub mod timers;

pub use margo_ui_kit::*;

use chrono::Local;
use controls::Feedback;
use controls::body;
use controls::group;
use controls::setting;
use rune::{El, Tx, col, el, oklcha, row};
use rune_kit::Kit;
use std::fs;
