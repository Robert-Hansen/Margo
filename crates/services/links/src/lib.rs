//! OBS, lights, Twitch and UniFi.
pub mod attempt;
pub mod console;
pub mod links;
mod streams;
pub mod used;

pub use margo_services_house as house;
pub use margo_services_player::*;
pub use margo_services_twitch as twitch;
pub use margo_services_unifi as unifi;

use std::time::{Duration, Instant};
