//! The widget for rain in the next two hours.
pub mod rain;

pub use margo_ui_kit::*;

use rune::{Color, El, LineCap, Shape, Tx, canvas, col, el, row};
use std::time::Instant;
