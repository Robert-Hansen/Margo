//! Folders, launchers and macros.
pub mod folder;
pub mod setup;

pub use margo_ui_timers::*;

use controls::Feedback;
use controls::SelectField;
use controls::group;
use controls::muted;
use controls::setting;
use rune::{Color, El, Tx, col, el, oklcha, row};
use rune_kit::Kit;
use std::time::Instant;
