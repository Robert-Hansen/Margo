//! Charts and their settings.
pub mod appearance;
pub mod charts;
pub mod dashboard;
pub mod faces;
pub mod layout;

pub use margo_ui_kit::*;

use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::muted;
use rune::{Color, El, col, el, oklcha, row};
use rune_kit::Kit;
