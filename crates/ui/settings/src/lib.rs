//! The pages of Preferences.
pub mod access;
pub mod automation;
pub mod finder;
pub mod prefs;
pub mod scenes;
pub mod screens;
pub mod strip;

pub use margo_ui_backup as backup_ui;
pub use margo_ui_connections as connections;
pub use margo_ui_others as others;
pub use margo_ui_profiles::*;
pub use margo_ui_release as release_ui;
pub use margo_ui_support::licenses;

use controls::Feedback;
use controls::body;
use controls::group;
use controls::muted;
use controls::setting;
use finder::{also, findable};
use rune::{El, TextStyle, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
