pub use margo_ui_feeds::dashboard::*;

use super::*;

pub fn clock_settings(s: &Deck, w: f32, k: &Kit, i: usize) -> El {
    let styles = faces::picker(
        s,
        w,
        i,
        &[
            t!("style-digital"),
            t!("style-analog"),
            t!("style-split"),
            t!("style-stacked"),
        ],
    );
    let time = controls::choice(
        k,
        "clock",
        &[t!("clock-24-hour"), t!("clock-12-hour")],
        s.options.twelve.into(),
        |s, v| s.options.twelve = v == 1,
    );
    let secs = controls::toggle(t!("clock-show-seconds"), s.options.seconds)
        .on_toggle(|s: &mut Deck| {
            s.options.seconds ^= true;
            save(s)
        })
        .build(k)
        .clickable();
    let date = controls::choice(
        k,
        "date",
        &[t!("clock-date-written"), t!("clock-date-numeric")],
        s.options.numeric.into(),
        |s, v| s.options.numeric = v == 1,
    );
    col().gap(10.).child(styles).child(group(
        w,
        vec![
            setting(t!("clock-format"), "", time),
            setting(t!("clock-show-seconds"), "", secs),
            setting(t!("clock-date"), "", date),
        ],
    ))
}

pub fn widget(
    s: &Deck,
    i: usize,
    w: f32,
    h: f32,
    preview: bool,
    style: u8,
    mode: u8,
    id: u64,
) -> El {
    let (width, height) = match i {
        0 | 1 => (680., 295.),
        2 => (750., 285.),
        3 => (675., 235.),
        _ => (738., 680.),
    };
    let u = (w / width).min(h / height);
    match i {
        0 | 1 => {
            let sensors = devices::catalogue(s);
            let mask = devices::sensor_mask(mode);
            let count = mask.count_ones() as f32;
            let u = (w / (count * 290. + (count - 1.) * 26.)).min(h / 295.);
            let (keys, style, rules) = devices::readings(s, id, i);
            let labels = devices::labels(s, id);
            let make = |j: usize| {
                dial(
                    s,
                    id,
                    j,
                    sensors.iter().find(|m| m.key == keys[j]),
                    &labels[j],
                    style & (1 << j) != 0,
                    u,
                    &rules,
                )
            };
            (0..devices::MAX_SENSORS)
                .filter(|j| mask & (1 << j) != 0)
                .fold(row().center().gap(26. * u), |gauges, j| {
                    gauges.child(make(j))
                })
        }
        2 => face(s, style, w, h, false),
        3 => weather(
            s,
            if mode == 1 {
                (w / 690.).min(h / 302.)
            } else {
                u
            },
            mode == 1,
        ),
        _ => {
            let card = style == 1;
            let pad = if card {
                w.min(h) * 0.051
            } else {
                w.min(h) * 0.034
            };
            let needed = match mode {
                1 => 360.,
                2 => 232.,
                _ => 674.,
            };
            let scale = ((w - pad * 2.) / 694.).min((h - pad * 2.) / needed);
            let mut surface = el().size(w, h).center();
            if card {
                surface = surface
                    .radius(w.min(h) * [0.068, 0.034, 0.12][s.options.corners as usize])
                    .gradient(
                        tint(s).alpha([0.15, 0., 0.32][s.options.tint as usize]),
                        ink(0.25),
                    )
                    .border(scale, ink(0.36))
            }
            surface.child(audio(s, scale, preview, w - 2. * pad, h - 2. * pad, mode))
        }
    }
}

pub fn draw(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    let mut surface = backdrop(s, w, h);
    if preview {
        let (long, high) = layout::shape(s.tall);
        let u = (w / long).min(h / high);
        return surface.child(layout::board(s, s.page, long * u, high * u, true));
    }
    if s.swipe.width.replace(w) != w {
        s.swipe.position(s.page, 0., None)
    }
    for page in [
        s.page,
        (s.page + s.layouts.len() - 1) % s.layouts.len(),
        (s.page + 1) % s.layouts.len(),
    ]
    .into_iter()
    .take(s.layouts.len().min(3))
    {
        let position = s.swipe.offsets[page].smooth(rune::Spring::new(0.32, 0.));
        let board = if page == s.page {
            layout::board(s, page, w, h, false)
        } else {
            layout::beside(s, page, w, h)
        };
        surface = surface.child(board.absolute(0., 0.).live_offset(position));
    }
    if layout::touch::active(s) {
        return surface;
    }
    let of = (s.profile, s.names[s.page]);
    let look = themes::number(themes::of(s, s.page));
    if let Some((old, t)) = flair::wiped(flair::Part::Display, of, look) {
        let old = themes::trying(themes::numbered(old), || {
            layout::board(s, s.page, w, h, false)
        });
        surface = surface.child(flair::over(flair::Part::Display, old, [w, h], t))
    }
    if let Some(dots) = strip::dots(s, w, h) {
        surface = surface.child(dots)
    }
    swipe_gesture(surface, layout::unit(w, h), |_| {})
}
