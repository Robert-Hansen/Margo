pub mod flair;
pub mod glide;
pub mod icons;
pub mod notices;
pub mod options;
pub mod thresholds;

pub use margo_themes_base::*;

use rune::{Color, El, el, oklcha, text};
use std::time::{Duration, Instant};
