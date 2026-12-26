//! The lyrics widget: the line that is sung now, large enough to read from a distance.
//! And similar songs that keep the queue going.
pub use margo_ui_kit::ytm::lines::KIND;
pub use margo_ui_kit::ytm::lines::*;

use super::*;

pub fn tile(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    let m = &s.ytm;
    let u = (w / 470.).min(h / 200.);
    let inner = w - 36. * u;
    let message = |title: &str, text: &str| {
        col()
            .size(w, h)
            .center()
            .gap(8. * u)
            .child(label(title, 27. * u, ink(1.)).max_w(inner).truncate_fade())
            .child(label(text, 20. * u, ink(0.8)).max_w(inner).truncate_fade())
    };
    let example = [
        (0, "Rain on the window".to_string()),
        (1000, "and the whole town is asleep".to_string()),
        (2000, "I turn the music up".to_string()),
    ];
    let song = m.now();
    let content = if preview {
        verse(&example, 1, "", [w, h, u])
    } else if m.engine.is_none() && !cfg!(any(test, feature = "testing")) && !scene_runs()
        || song.is_none()
    {
        message(t!("widgets-lyrics"), t!("lyrics-choose-song"))
    } else if m.timed.is_empty() {
        let title = song.map(|t| if t.song.is_empty() { &t.title } else { &t.song });
        message(
            title.map_or(t!("widgets-lyrics"), String::as_str),
            match m.lyrics {
                Some(_) => t!("lyrics-none"),
                None if m.asking => t!("lyrics-looking"),
                None => t!("lyrics-play"),
            },
        )
    } else {
        let ms = m.time_ms().saturating_add_signed(m.prefs.offset.into());
        #[cfg(debug_assertions)]
        let ms = filmed(&m.timed).unwrap_or(ms);
        let n = m.timed.partition_point(|l| l.0 <= ms);
        let id = song.map_or("", |t| &t.id);
        verse(&m.timed, n.saturating_sub(1), id, [w, h, u])
    };
    if preview {
        return content;
    }
    gesture(content.label(t!("lyrics-open-music")), u, |s| {
        s.ytm.launch()
    })
    .key("lyrics-widget")
}

/// Time that goes by without a song, for films of the widget in the documentation.
#[cfg(debug_assertions)]
fn filmed(lines: &[(u64, String)]) -> Option<u64> {
    static START: std::sync::LazyLock<Option<Instant>> =
        std::sync::LazyLock::new(|| std::env::var_os("MARGO_SAMPLE").map(|_| Instant::now()));
    if shows::on() {
        return None;
    }
    let gone = START.as_ref()?.elapsed().as_secs() as usize / 2;
    Some(lines[gone % lines.len()].0)
}

fn scene_runs() -> bool {
    std::env::args().any(|a| a == "--scene" || a == "--snap")
}

/// Splits a line so that it is as large as the space allows: one large row if it fits, or else
/// up to three smaller ones.
fn fitted(text: &str, inner: f32, space: f32, most: f32) -> (f32, Vec<String>) {
    let width = |t: &str| rune_text::measure(t, &[], studio::font(100., 600.), None).0;
    let mut best = (0., Vec::new());
    for count in 1..=3usize {
        let limit = text.chars().count().div_ceil(count) + if count > 1 { 6 } else { 0 };
        let parts = work::wrapped(text, limit, count);
        let widest = parts.iter().map(|p| width(p)).fold(1., f32::max);
        let size = (inner / widest * 100.)
            .min(space / (parts.len() as f32 * 1.25))
            .min(most);
        if size > best.0 * 1.12 {
            best = (size, parts)
        }
    }
    best
}

/// The line that is sung now between its neighbours. When the song goes on, the next line grows
/// into the middle and the old one shrinks out of it, as in the player.
pub fn verse(lines: &[(u64, String)], now: usize, song: &str, [w, h, u]: [f32; 3]) -> El {
    let inner = w - 36. * u;
    let small = 21. * u;
    let row = small * 1.45;
    let space = h - 2. * row - 30. * u;
    let step = f32::midpoint(space, row) + 9. * u;
    let mut pane = el().size(w, h).clip_rounded(0.);
    // One more on each side waits unseen for its turn.
    for (i, line) in lines
        .iter()
        .enumerate()
        .take(now + 3)
        .skip(now.saturating_sub(2))
    {
        let text = line.1.trim();
        let away = i as f32 - now as f32;
        let on = i == now;
        let name = format!("verse-{song}-{i}");
        let key = format!("{name}-{w:.0}-{h:.0}");
        // The same words twice, small and large. They change over while the line moves.
        let layer = |part: &str, body: El, size: f32, clear: f32| {
            let layer = el()
                .absolute(0., 0.)
                .size(inner, space)
                .center()
                .child(body)
                .key(part.to_string());
            let live = glide::amount(&format!("{key}-{part}-size"), size)
                .zip(glide::amount(&format!("{key}-{part}"), clear));
            match live {
                Some((size, clear)) => layer
                    .live_scale(size.smooth(glide::PACE))
                    .live_opacity(clear.smooth(glide::PACE)),
                None => layer.scale(size).opacity(clear),
            }
        };
        // A long line gets smaller or breaks in two, so that none of it is missing.
        let (small, rows) = if text.is_empty() {
            (small, Vec::new())
        } else {
            fitted(text, inner, row, small)
        };
        let small = small.max(1.);
        let (big, parts) = if away.abs() < 1.5 {
            fitted(
                if text.is_empty() { "♪" } else { text },
                inner,
                space,
                76. * u,
            )
        } else {
            (small, Vec::new())
        };
        let big = big.max(1.);
        let mut large = col().center();
        for part in parts {
            large = large.child(label(part, big, ink(1.)))
        }
        let mut little = col().center();
        for part in rows {
            little = little.child(label(part, small, ink(0.62)))
        }
        let seen = |yes: bool| if yes { 1. } else { 0. };
        let y = (h - space) / 2. + away * step;
        let body = el()
            .size(inner, space)
            .absolute(18. * u, y)
            .child(layer(
                "small",
                little,
                if on { big / small } else { 1. },
                seen(away.abs() == 1.),
            ))
            .child(layer(
                "large",
                large,
                if on { 1. } else { small / big },
                seen(on),
            ));
        pane = pane.child(glide::place(body, &key, [18. * u, y, inner, space], None).key(name))
    }
    pane
}

pub fn scene(s: &mut Deck) {
    widget_scene(s);
    s.layouts[0] = [(0, 14, 5), (14, 8, 3), (22, 26, 8)]
        .map(|(x, w, h)| {
            let mut r = layout::sized(KIND, w, h);
            r.place(x, 0);
            r
        })
        .into();
    s.ytm.lyrics = Some(String::new());
    s.ytm.timed = [
        (40_000, "Rain on the window"),
        (
            45_000,
            "and the whole town is asleep while we are driving home",
        ),
        (52_000, "I turn the music up"),
        (57_000, "every light is ours tonight"),
        (61_000, "and the road goes on"),
    ]
    .map(|(at, t)| (at, t.to_string()))
    .into()
}
