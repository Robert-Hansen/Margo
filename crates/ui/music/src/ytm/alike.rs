//! Similar songs in the place of lyrics that a song does not have.
pub use margo_ui_kit::ytm::alike::*;

use super::*;

const ROW: f32 = 76.;
const SPACE: f32 = 8.;

fn nothing(w: f32, h: f32, u: f32) -> El {
    col()
        .size(w, h)
        .center()
        .child(label(t!("lyrics-unavailable"), 26. * u, ink(0.76)))
}

fn line(s: &Deck, i: usize, t: &Item, w: f32, u: f32) -> El {
    let time = if t.len > 0 { 80. * u } else { 0. };
    let room = w - (66. + 18. + 12. + TOUCH) * u - time;
    let face = row()
        .size(w - (TOUCH + 12.) * u, ROW * u)
        .center_y()
        .gap(18. * u)
        .radius(14. * u)
        .hover(ink(1.).alpha(0.07))
        .press(ink(1.).alpha(0.12))
        .child(cover(s, t, 66. * u, false))
        .child(
            col()
                .w(room - 18. * u)
                .gap(3. * u)
                .child(music::scrolling_label(
                    &t.title,
                    25. * u,
                    room - 18. * u,
                    ink(1.),
                ))
                .child(music::scrolling_label(
                    &t.artist,
                    20. * u,
                    room - 18. * u,
                    ink(0.8),
                )),
        )
        .children((t.len > 0).then(|| label(clock(t.len), 20. * u, ink(0.8))))
        .role("button")
        .label(t.title.clone())
        .focusable(true)
        .clickable()
        .on_press(move |s: &mut Deck| s.ytm.play_alike(i))
        .key(format!("ytm-alike-{i}"));
    let d = TOUCH * u;
    let button = if s.ytm.waits(&t.id) {
        el().size(d, d)
            .center()
            .label(t!("music-in-queue", name = t.title.as_str()))
            .child(flair::turn(
                icons::symbol("check", 30. * u, charts::accent(s)).key("check"),
            ))
    } else {
        let name = t!("music-queue-song", name = t.title.as_str());
        icon_button("plus", &name, d, false, move |m| m.queue_alike(i))
            .fill(ink(1.).alpha(0.1))
            .hover(ink(1.).alpha(0.17))
            .press(ink(1.).alpha(0.24))
    };
    row()
        .size(w, ROW * u)
        .center_y()
        .gap(12. * u)
        .child(face)
        .child(button.key(format!("ytm-alike-add-{i}")))
}

pub fn list(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    if local_audio() || m.alike.rows.as_ref().is_some_and(Vec::is_empty) {
        return nothing(w, h, u);
    }
    let head = row()
        .size(w, TOUCH * u)
        .center_y()
        .gap(16. * u)
        .child(label(t!("music-similar"), 27. * u, ink(1.)))
        .child(label(t!("music-no-lyrics"), 20. * u, ink(0.8)));
    let below = h - (TOUCH + 12.) * u;
    let mut rows = col().size(w, below).gap(SPACE * u);
    if let Some(songs) = &m.alike.rows {
        for (i, t) in songs.iter().enumerate() {
            rows = rows.child(line(s, i, t, w - 20. * u, u))
        }
        rows = flair::arrive(rows.scroll(rune::ScrollSpec::default()).key("ytm-alike"))
    } else {
        let count = (below / ((ROW + SPACE) * u)).floor().min(8.) as usize;
        for i in 0..count {
            rows = rows.child(flair::bone(w - 20. * u, ROW * u, i as f32 * 0.4))
        }
    }
    col().size(w, h).gap(12. * u).child(head).child(rows)
}
