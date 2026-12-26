mod days;
mod dials;
mod editor;
mod mixer;

pub use days::*;
pub use dials::*;
pub use editor::*;
pub use margo_ui_instruments::dashboard::*;
pub use mixer::*;

use super::*;
use rune::{LineCap, Shape, canvas};

pub fn face(s: &Deck, style: u8, w: f32, h: f32, compact: bool) -> El {
    face_at(s, style, w, h, compact, themes::clock().naive_local())
}

/// What is behind the widgets.
pub fn backdrop(s: &Deck, w: f32, h: f32) -> El {
    let base = if s.options.ground == 0 {
        ink(0.115)
    } else {
        ink(0.21)
    };
    let mut surface = el().size(w, h).center().fill(base);
    if let Some(bg) = extras::wallpaper(s, w, h) {
        surface = surface.child(bg)
    }
    surface
}
