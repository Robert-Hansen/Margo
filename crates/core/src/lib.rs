pub mod access;
pub mod appearance;
pub mod backup;
pub mod charts;
pub mod controls;
pub mod dashboard;
pub mod deck;
pub mod devices;
pub mod dice;
pub mod drinks;
pub mod finder;
pub mod folder;
pub mod guide;
pub mod identify;
pub mod instruments;
pub mod lag;
pub mod layout;
pub mod needs;
pub mod notices;
pub mod others;
pub mod output;
pub mod own;
pub mod playback;
pub mod power;
pub mod profiles;
pub mod race;
pub mod scenes;
pub mod screens;
pub mod setup;
pub mod stacks;
pub mod startup;
pub mod support;
pub use margo_services_rain as rain;
pub use margo_services_release as release;
pub mod telemetry;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod themes;
pub mod thresholds;
pub mod timers;
#[cfg(not(windows))]
pub mod unix;
pub mod updates;
pub mod voice;
pub mod window_memory;
pub mod work;
pub mod ytm;

pub use deck::*;
pub use margo_content::extras;
pub use margo_layout::faces;
pub use margo_look::*;
pub use margo_profiles::{commands, strip};
pub use margo_sensors_battery::*;
pub use margo_sensors_game::*;
pub use margo_sensors_tasks::*;
pub use margo_services_agents as agents;
pub use margo_services_calendar::*;
pub use margo_services_day as day;
pub use margo_services_feeds::*;
pub use margo_services_links::*;
pub use margo_services_messages as messages;
pub use margo_services_playback::*;

use chrono::Local;
use input::media;
use rune::DisplayTarget;
use rune::{Color, El, Tx, el};
use std::{
    fs,
    time::{Duration, Instant},
};
use sysinfo::System;
