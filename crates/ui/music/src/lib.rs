//! The YouTube Music page and its widgets.
pub mod layout;
pub mod ytm;

pub use margo_ui_kit::*;

use controls::Feedback;
use rune::{Color, El, col, el, oklcha, row};
use rune_kit::Kit;
use std::time::Instant;
