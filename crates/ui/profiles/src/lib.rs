//! Profiles, shortcuts and what happens at the start.
pub mod commands;
pub mod identify;
pub mod output;
pub mod pages;
pub mod profiles;
pub mod setup;
pub mod shortcuts;
pub mod startup;

pub use margo_ui_unpack::*;
pub use pages::*;

use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::group;
use controls::muted;
use controls::setting;
use finder::{also, findable};
use rune::{Cx, El, Tx, col, el, oklcha, row};
use rune::{
    DisplayTarget, OverlayInput, OverlayLevel, OverlayOptions, OverlayPlacement, OverlaySpec,
};
use rune_kit::{ButtonVariant, Kit};
use std::{
    fs,
    time::{Duration, Instant},
};
