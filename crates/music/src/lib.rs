pub mod voice;
pub mod ytm;

pub use margo_look::*;
pub use margo_services_calendar::*;
pub use margo_services_feeds::*;
pub use margo_services_links::*;
pub use margo_services_playback::*;
pub use margo_services_timers::*;

use rune::{Color, El, el, oklcha};
use std::time::{Duration, Instant};
