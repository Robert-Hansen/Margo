//! Sensors, histories and thresholds.
pub mod charts;
pub mod devices;
pub mod instruments;
pub mod thresholds;

pub use margo_ui_charts::*;

use chrono::Local;
use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::group;
use controls::muted;
use controls::setting;
use rune::{Color, El, col, el, row};
use rune_kit::Kit;
use std::time::Instant;
