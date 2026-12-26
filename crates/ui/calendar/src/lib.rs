//! Appointments and meetings.
pub mod appearance;
pub mod calendar;
pub mod charts;
pub mod dashboard;
pub mod devices;
pub mod extras;
pub mod faces;
pub mod instruments;
pub mod layout;
pub mod lookup;
pub mod music;
pub mod themes;
pub mod thresholds;
pub mod timers;
pub mod work;

pub use margo_ui_gauges::*;

use chrono::Local;
use controls::setting;
use rune::{El, Tx, col, el, row};
use rune_kit::Kit;
