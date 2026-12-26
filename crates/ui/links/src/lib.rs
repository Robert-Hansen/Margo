//! OBS and lights.
pub mod links;
pub mod scenes;

pub use margo_ui_calls::*;

use controls::Feedback;
use rune::{Color, El, col, el, oklcha, row};
use std::time::Duration;
