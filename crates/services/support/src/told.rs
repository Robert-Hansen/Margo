//! That something was copied, and how far its button is on the way to green and back.
use std::time::{Duration, Instant};

/// How long the page says that the log was copied.
pub const COPIED: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Log,
    /// The line with this number.
    Line(u64),
}

/// Something that was copied, or that was said to be until now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Told {
    pub at: Instant,
    pub what: What,
    /// How many rows of text that were.
    pub rows: usize,
}

impl Told {
    pub fn now(what: What, rows: usize) -> Self {
        let at = Instant::now();
        Self { at, what, rows }
    }

    /// How much of a change is over that began then and takes this many seconds.
    pub fn part(&self, seconds: f32) -> f32 {
        (self.at.elapsed().as_secs_f32() / seconds).min(1.)
    }
}
