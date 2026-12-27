//! Frame rates and which game is running.
pub mod game;

pub use margo_sensors_hardware::*;

use chrono::Local;
use std::{path::Path, time::Instant};
