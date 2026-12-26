//! Dice and coins.
pub mod coin;
pub mod dice;
mod fall;
mod solid;

pub use margo_ui_kit::*;

use margo_ui_kit::dice::Rolls;
use rune::{Color, El, col, el, row, text};
use shapes::{Point, Sketch, blend, darker, lighter, oval, pen};
use std::f32::consts::{PI, TAU};
use std::hash::BuildHasher;
use std::time::Instant;

/// How a die or a coin is drawn.
pub struct Look {
    pub mode: u8,
    pub face: u8,
    /// Only to look at, and without words.
    pub preview: bool,
}

/// One of `count` results, from 0.
fn chance(id: u64, count: u64) -> i32 {
    let seed = std::collections::hash_map::RandomState::new().hash_one((id, Instant::now()));
    (seed % count) as i32
}
