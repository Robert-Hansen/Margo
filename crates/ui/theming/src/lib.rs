//! The page that picks a theme.
pub mod themes;

pub use margo_ui_board::*;

use controls::Feedback;
use controls::body;
use controls::muted;
use finder::findable;
use rune::{El, TextStyle, col, el, row, text};
use rune_kit::Kit;
