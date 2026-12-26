pub use margo_ui_kit::layout::*;

use super::*;

pub fn daily_layout(s: &mut Deck) {
    s.layouts[0] = [
        (timers::KIND, 0, 0, 12, 6),
        (timers::KIND, 0, 6, 6, 4),
        (calendar::KIND, 12, 0, 10, 8),
        (calendar::KIND, 12, 8, 6, 4),
        (clipboard::KIND, 22, 0, 10, 8),
        (clipboard::KIND, 22, 8, 6, 4),
        (game::KIND, 32, 0, 10, 6),
        (game::KIND, 32, 6, 6, 4),
    ]
    .map(|(kind, x, y, w, h)| Widget {
        id: fresh_id(),
        ..rect(kind, x, y, w, h)
    })
    .into();
}

pub fn macro_layout(s: &mut Deck) {
    s.layouts[0] = [(0, 4, 5), (5, 5, 6), (11, 9, 6), (21, 3, 3)]
        .map(|(x, w, h)| Widget {
            id: fresh_id(),
            ..rect(folder::MACRO, x, 0, w, h)
        })
        .into();
}
