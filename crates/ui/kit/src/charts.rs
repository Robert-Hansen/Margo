pub use margo_core::charts::*;

use super::*;

pub fn accent(s: &Deck) -> Color {
    if let Some(c) = studio::local_accent().or_else(themes::accent) {
        return c;
    }
    // Lift dark theme accents on thin strokes, preserving the selected hue.
    let mut c = tint(s);
    c.r += 0.18 * (1. - c.r);
    c.g += 0.18 * (1. - c.g);
    c.b += 0.18 * (1. - c.b);
    c
}
