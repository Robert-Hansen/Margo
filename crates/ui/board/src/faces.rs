pub use margo_ui_feeds::faces::names;
pub use margo_ui_feeds::faces::*;

use super::*;

pub fn picker(s: &Deck, w: f32, i: usize, names: &[&str]) -> El {
    let p = s.page;
    let item = s.layouts[p][i];
    let clock = kinds::is_clock(item.kind);
    let active = if clock { item.style } else { item.face };
    preview_row(
        "face",
        layout::name(item.kind),
        w,
        names,
        active as usize,
        |id, width, height| {
            if clock {
                studio::widget(s, item.look, || {
                    dashboard::face(s, id as u8, width, height, false)
                })
            } else {
                studio::widget(s, item.look, || {
                    let mut sample = item;
                    sample.face = id as u8;
                    extras::draw(s, sample, width, height, true)
                })
            }
        },
        move |s, id| layout::change_face(s, i, id as u8),
    )
}
