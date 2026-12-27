#[cfg(test)]
mod fields;
pub mod guard;
pub mod guide;
pub mod previews;
#[cfg(debug_assertions)]
pub mod shows;
#[cfg(not(debug_assertions))]
#[path = "shows_off.rs"]
pub mod shows;
pub mod side;
pub mod stacks;
pub mod stage;
pub mod strip;
pub mod waits;
pub mod window;
pub mod window_memory;
pub mod ytm;

pub use margo_ui_quick as quick;
pub use margo_ui_settings::*;
pub use window::*;

use chrono::Local;
use controls::Feedback;
use controls::body;
use controls::muted;
use rune::{
    App, OverlayInput, OverlayLevel, OverlayOptions, OverlayPlacement, OverlaySpec, WindowSpec,
};
use rune::{AppSpec, Color, Cx, El, TextStyle, Tx, col, el, oklcha, row, text};
use rune_kit::{ButtonVariant, Kit};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};
