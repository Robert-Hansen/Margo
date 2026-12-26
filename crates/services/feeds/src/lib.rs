//! News, pull requests and stocks.
pub mod lookup;
pub mod work;

pub use margo_services_calendar::*;

use chrono::Local;
use rune::Tx;
use std::time::{Duration, Instant};
