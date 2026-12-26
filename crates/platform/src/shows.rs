//! Screens for the pictures in the documentation, filled with made up apps, songs and people.
//! Only a debug build has this. `scripts/showcase.py` starts it with a plan like
//! `cassette|78.1:0,0,24,8|14:24,0,18,12`: a theme, then widgets with mode and place.
use super::*;
use std::sync::LazyLock;

pub static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// Seconds since the film began.
pub fn moment() -> f32 {
    let still = std::env::var("MARGO_MOMENT").ok();
    still
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| START.elapsed().as_secs_f32())
}

pub static PLAN: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("MARGO_SHOW").ok());

pub fn on() -> bool {
    cfg!(debug_assertions) && PLAN.is_some()
}

/// A value that wanders calmly around `middle`.
pub fn wave(t: f32, seed: f32, middle: f32, swing: f32) -> f32 {
    middle
        + swing
            * (0.6 * (t / 4.1 + seed).sin()
                + 0.3 * (t / 1.9 + seed * 2.3).sin()
                + 0.1 * (t / 0.9 + seed).cos())
}

pub const MEMORY: fn(f32) -> f32 = |t| wave(t / 5., 2., 47., 4.);

/// Memory in percent, while a film runs.
pub fn memory() -> f32 {
    MEMORY(moment())
}
