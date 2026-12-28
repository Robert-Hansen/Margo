//! Everything that pages and widgets share: controls, gestures, short motions, messages.
pub mod appearance;
pub mod bones;
pub mod charts;
pub mod connections;
pub mod controls;
pub mod devices;
pub mod finder;
pub mod flair;
pub mod folder;
pub mod gesture;
pub mod keyboard;
pub mod languages;
pub mod links;
pub mod logo;
pub mod music;
pub mod needs;
pub mod notices;
pub mod pen;
pub mod remind;
pub mod setup;
pub mod shapes;
pub mod sheet;
pub mod studio;
pub mod themes;
pub mod updates;
pub mod weather;
pub mod work;

pub use gesture::*;
pub use margo_core::*;

use controls::Feedback;
use controls::SelectField;
use controls::body;
use controls::muted;
use controls::setting;
use rune::{Color, El, TextStyle, Tx, col, el, oklcha, row, text};
use rune_kit::Kit;
use std::{
    fs,
    time::{Duration, Instant},
};
