pub mod devices;
pub mod paint;
pub mod prelude;
pub mod studio;
pub mod themes;
pub mod thresholds;

pub use margo_platform::*;
pub use paint::*;

use chrono::Local;
use rune::{Color, El, TextStyle, col, el, oklcha, row, text};
use std::{fs, time::Instant};
