//! OBS, lights and Twitch.
pub mod attempt;
pub mod links;
mod streams;
pub mod used;

pub use margo_services_player::*;
pub use margo_services_twitch as twitch;

use std::time::{Duration, Instant};
