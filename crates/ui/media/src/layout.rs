pub use margo_ui_gauges::layout::*;

use super::*;

pub fn compact_player(s: &mut Deck) {
    s.layouts[0][0] = rect(kinds::NOW_PLAYING, 0, 0, 8, 4);
}

pub fn media_scene(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = vec![
        rect(kinds::IMAGE, 0, 0, 24, 12),
        rect(kinds::SLIDESHOW, 24, 0, 24, 12),
    ];
    select(s, 0)
}
