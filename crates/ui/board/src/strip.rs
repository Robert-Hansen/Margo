//! Comfort on the touch display: dimming while nobody is around, and the dots that show
//! which screen is open.
pub use margo_ui_tasks::strip::*;

use super::*;

pub fn dots(s: &Deck, w: f32, h: f32) -> Option<El> {
    let count = s.layouts.len();
    if count < 2 {
        return None;
    }
    let u = layout::unit(w, h).max(0.5);
    let line = themes::on_screen(s, s.page, || {
        let mut line = row()
            .h(46. * u)
            .px(20. * u)
            .center_y()
            .gap(11. * u)
            .radius(23. * u)
            .fill(ink(0.16).alpha(0.94))
            .border(1., ink(0.4));
        if count > 16 {
            line = line.child(label(format!("{} / {count}", s.page + 1), 21. * u, ink(1.)))
        } else {
            for i in 0..count {
                let here = i == s.page;
                line = line.child(
                    el().size(if here { 38. } else { 14. } * u, 14. * u)
                        .radius(7. * u)
                        .fill(if here { charts::accent(s) } else { ink(0.62) }),
                )
            }
        }
        line
    });
    Some(
        row()
            .key("screen-dots")
            .absolute(0., h - 62. * u)
            .size(w, 46. * u)
            .center()
            .inert()
            .child(line)
            .live_offset(s.swipe.dots.place.smooth(rune::Spring::new(0.3, 0.))),
    )
}
