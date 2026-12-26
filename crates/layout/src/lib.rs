//! Where widgets lie on a screen, how large each may be, and how this is saved.
pub mod faces;
pub mod folder;
pub mod layout;
pub mod panel;

pub use margo_music::*;
pub use margo_music::{devices, voice, ytm};
pub use margo_sensors_battery::battery;
pub use margo_sensors_game::game;
pub use margo_sensors_tasks::tasks;

use std::time::Instant;
