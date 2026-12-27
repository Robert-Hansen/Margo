//! Frame rates and past games.
pub mod appearance;
pub mod charts;
pub mod dashboard;
pub mod devices;
pub mod extras;
pub mod faces;
pub mod game;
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
use controls::body;
use controls::setting;
use rune::{Color, El, col, row};
use rune_kit::Kit;
use std::{path::Path, time::Instant};
