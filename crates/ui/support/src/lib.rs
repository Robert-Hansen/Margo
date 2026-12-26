//! The pages of Preferences that help when something is wrong.
mod about;
mod copy;
pub mod licenses;
mod log;
mod report;

pub use about::about_page;
pub use licenses::licenses_dialog;
pub use report::report_dialog;

pub use log::{log_page, log_tools};

use controls::{Feedback, body, muted};
use margo_ui_profiles::*;
use rune::{El, TextStyle, Tx, col, el, row, text};
use rune_kit::Kit;
