//! Now Playing for someone at the other end of the room: no buttons, and everything large.
pub use margo_ui_kit::ytm::calm::*;

use super::*;

/// A text that gets smaller before it needs more than one line.
fn fitted(text: &str, size: f32, w: f32, least: f32) -> f32 {
    let wide = rune_text::measure(text, &[], studio::font(size, 600.), None).0;
    size * (w / wide.max(1.)).clamp(least, 1.)
}

fn verse(m: &State, w: f32, color: Color, u: f32) -> Option<El> {
    let ms = m.time_ms().saturating_add_signed(m.prefs.offset as i64);
    let (n, _) = stage::phase_at(&m.timed, ms);
    let (_, line) = m.timed.get(n.checked_sub(1)?)?;
    let size = fitted(line, 38. * u, w, 0.68);
    let line = label(line, size, color)
        .max_w(w)
        .wrap()
        .key(format!("calm-line-{}-{n}", m.g));
    Some(flair::come(line, [0., 20. * u], 0.))
}

fn names(m: &State, t: &Item, w: f32, u: f32) -> El {
    let clock = chrono::Local::now().format("%H:%M").to_string();
    let taken = rune_text::measure(&clock, &[], studio::font(44. * u, 600.), None).0;
    let room = w - taken - 28. * u;
    let title = fitted(&t.title, 44. * u, room, 0.6);
    let names = col()
        .w(room)
        .gap(5. * u)
        .child(music::scrolling_label(&t.title, title, room, ink(1.)))
        .child(music::scrolling_label(&t.artist, 22. * u, room, ink(0.86)))
        .key(format!("calm-song-{}", m.g));
    let names = if stage::fresh(m) {
        flair::come(names, [m.turn * 40. * u, 0.], 0.)
    } else {
        names
    };
    row()
        .w(w)
        .gap(28. * u)
        .child(names)
        .child(label(clock, 44. * u, ink(1.)))
}

/// How far the song is, and the one after it.
fn below(s: &Deck, t: &Item, w: f32, u: f32) -> El {
    let m = &s.ytm;
    let mut all = col().w(w).gap(13. * u);
    if t.len > 0 {
        let thick = 5. * u;
        let track = el().size(w, thick).clip_rounded(thick / 2.).fill(ink(0.4));
        all = all.child(track.child(el().size(w * m.fraction(), thick).fill(ink(1.))))
    }
    let next = m.upcoming().and_then(|i| m.queue.get(i));
    all.children(next.map(|next| {
        let text = t!("music-next", name = next.title.as_str());
        let room = w - 46. * u;
        row()
            .center_y()
            .gap(12. * u)
            .child(cover(s, next, 34. * u, false))
            .child(music::scrolling_label(&text, 18. * u, room, ink(0.86)))
    }))
}

fn face(s: &Deck, w: f32, h: f32) -> Option<El> {
    let m = &s.ytm;
    let t = m.now()?;
    let beside = w >= 1.3 * h;
    let u = if beside {
        (h / 360.).min(w / 900.)
    } else {
        (w / 420.).min(h / 640.)
    };
    let pad = 24. * u;
    let (d, wide, tall) = if beside {
        let d = 312. * u;
        (d, w - 3. * pad - d - 48. * u, d)
    } else {
        let d = (w - 2. * pad).min(h * 0.5);
        (d, w - 2. * pad, h - d - 3. * pad)
    };
    let words = col()
        .size(wide, tall)
        .child(names(m, t, wide, u))
        .child(el().grow(1.))
        .children(verse(m, wide, charts::accent(s), u))
        .child(el().grow(1.))
        .child(below(s, t, wide, u));
    let picture = sleeve(s, d, 0.036);
    Some(if beside {
        row()
            .size(w, h)
            .center_y()
            .child(el().w(pad))
            .child(picture)
            .child(el().w(48. * u))
            .child(words)
    } else {
        col()
            .size(w, h)
            .center()
            .gap(pad)
            .child(picture)
            .child(words)
    })
}

/// Covers the page as far as it is there. A touch anywhere brings the buttons back.
pub fn view(s: &Deck, w: f32, h: f32) -> Option<El> {
    let m = &s.ytm;
    let f = m.calm();
    if f <= 0. {
        return None;
    }
    let all = el()
        .absolute(0., 0.)
        .size(w, h)
        .fill(ink(0.135))
        .child(appearance::background(m, w, h).absolute(0., 0.))
        .child(face(s, w, h)?.absolute(0., 0.))
        .opacity(f)
        .role("button")
        .label(t!("music-wake"))
        .on_press(|s: &mut Deck| s.ytm.touched())
        .key("ytm-calm");
    Some(all)
}
