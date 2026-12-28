mod all;
mod draw;
mod edit;
mod grid;
mod menu;
mod pick;
mod samples;
mod shelf;
mod stack;
mod style;
pub mod touch;

pub use all::*;
pub use draw::*;
pub use edit::*;
pub use grid::*;
pub use margo_ui_feeds::layout::*;
pub use margo_ui_links::layout::*;
pub use margo_ui_music::layout::*;
pub use margo_ui_now_playing::layout::*;
pub use menu::*;
pub use samples::*;
pub use shelf::*;
pub use stack::{share, stack_settings};
pub use style::*;

use super::*;

fn vacant(list: &[Widget], kind: usize, x: f32, y: f32, tall: bool) -> Option<Widget> {
    candidates(kind, x, y, [0.5; 2], tall).find(|r| r.fits(list, None))
}

/// `long` is the long side of the display.
fn widget_gap(s: &Deck, page: usize, long: f32) -> f32 {
    themes::gap(s, page).unwrap_or([0., -0.09, 0.11][s.options.gaps as usize]) * long / COLS as f32
}

/// A grey that no theme changes.
fn plain(l: f32) -> Color {
    themes::outside(|| ink(l))
}

pub fn screen_menu(s: &mut Deck, p: usize, point: rune::PointerPress) {
    s.edit.menu = Some((Target::Screen(p), point))
}

/// A screen with one more widget.
fn room(s: &Deck, page: usize, r: Widget) -> Option<Vec<Widget>> {
    joined(&s.layouts[page], |list| nearest_space(list, None, r))
}

fn percent(part: i32, whole: i32) -> i32 {
    (part * 100 + whole / 2) / whole
}

/// How long the small pictures of the screens stay as they are, in seconds.
pub const THUMB: u64 = 10;

#[cfg(test)]
mod tests;
