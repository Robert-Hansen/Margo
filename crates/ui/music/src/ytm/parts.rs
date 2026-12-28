//! Buttons, sliders, covers and rows of songs.
use super::*;

pub fn slider(s: &Deck, w: f32, u: f32, seek: bool) -> El {
    let m = &s.ytm;
    let fraction = if seek { m.fraction() } else { m.level() }.clamp(0., 1.);
    if seek && m.now().is_none_or(|t| t.len == 0) {
        return el()
            .size(w, TOUCH * u)
            .center()
            .label(t!("music-no-duration"))
            .child(el().size(w, 7. * u).radius(4. * u).fill(ink(0.39)));
    }
    const KNOB: f32 = 28.;
    let x = (w - KNOB * u) * fraction;
    let thickness = if seek { 9. * u } else { 14. * u };
    el().size(w, TOUCH * u)
        .label(if seek {
            t!("music-position")
        } else {
            t!("music-volume")
        })
        .cursor(rune::Cursor::Pointer)
        .child(
            el().absolute(0., TOUCH / 2. * u - thickness / 2.)
                .size(w, thickness)
                .radius(thickness / 2.)
                .fill(ink(0.39)),
        )
        .child(
            el().absolute(0., TOUCH / 2. * u - thickness / 2.)
                .size(x + KNOB / 2. * u, thickness)
                .radius(thickness / 2.)
                .fill(charts::accent(s)),
        )
        .child(
            el().absolute(x, (TOUCH - KNOB) / 2. * u)
                .opacity(if !seek || m.prefs.appearance.knob || m.seeking.is_some() {
                    1.
                } else {
                    0.
                })
                .size(KNOB * u, KNOB * u)
                .radius(KNOB / 2. * u)
                .fill(ink(1.)),
        )
        .on_drag(move |s: &mut Deck, d, tx| {
            let m = &mut s.ytm;
            if d.cancelled || d.escaped {
                m.seeking = None;
                return;
            }
            let f = ((d.x - KNOB / 2. * u) / (d.w - KNOB * u)).clamp(0., 1.);
            if seek {
                if d.phase == rune::Phase::Up {
                    m.seeking = None;
                    m.seek((m.now().map_or(0, |t| t.len) as f32 * f * 1000.) as u64)
                } else {
                    m.seeking = Some(f)
                }
            } else {
                m.set_level(f)
            }
            tx.instant()
        })
}

pub fn key(name: &str, w: f32, h: f32, active: bool, action: impl Fn(&mut State) + 'static) -> El {
    el().size(w, h)
        .center()
        .radius(h * 0.32)
        .fill(if active { blue() } else { ink(0.275) })
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .clickable()
        .child(label(
            name,
            h * 0.365,
            if active {
                themes::over(blue())
            } else {
                ink(1.)
            },
        ))
        .on_press(move |s: &mut Deck| action(&mut s.ytm))
}

pub fn shuffle_control(s: &Deck, u: f32) -> El {
    let on = s.ytm.shuffle;
    mode_icon(
        s,
        "shuffle",
        if on {
            t!("music-shuffle-off")
        } else {
            t!("music-shuffle")
        },
        on,
        u,
        State::toggle_shuffle,
    )
}

pub fn repeat_control(s: &Deck, u: f32) -> El {
    let mode = s.ytm.repeat;
    mode_icon(
        s,
        if mode == Repeat::One {
            "repeat-one"
        } else {
            "repeat"
        },
        match mode {
            Repeat::Off => t!("music-repeat-queue"),
            Repeat::All => t!("music-repeat-song"),
            Repeat::One => t!("music-repeat-off"),
        },
        mode != Repeat::Off,
        u,
        State::cycle_repeat,
    )
}

pub fn heart_control(s: &Deck, t: &Item, u: f32, key: &str) -> El {
    let rating = s.ytm.ratings.get(t.rating_key());
    let liked = rating.is_some_and(|r| r.liked);
    let button = mode_icon(
        s,
        if liked { "heart-filled" } else { "heart" },
        if liked {
            t!("music-unlike")
        } else {
            t!("music-add-like")
        },
        liked,
        u,
        |m| m.request_rating(true),
    )
    .key(key.to_string());
    if rating.is_some_and(|r| r.pending) {
        button.opacity(0.52).inert()
    } else {
        button
    }
}

pub fn music_mark(u: f32, radius: f32) -> El {
    el().size(100. * u, 100. * u)
        .radius(radius * u)
        .gradient(Color::srgb(0xff4056), Color::srgb(0xff143b))
        .center()
        .child(
            el().size(70. * u, 70. * u)
                .radius(35. * u)
                .border(3. * u, Color::srgb(0xffffff))
                .center()
                .child(
                    rune::canvas(rune::Shape::new().fill(
                        vec![[5. * u, 0.], [5. * u, 30. * u], [31. * u, 15. * u]],
                        Color::srgb(0xffffff),
                    ))
                    .size(30. * u, 30. * u),
                ),
        )
}

pub fn tile(s: &Deck, w: f32, h: f32, mode: u8, nominal: f32, preview: bool) -> El {
    let m = &s.ytm;
    let u = (w / 360.).min(h / 232.);
    let controls = mode == 1;
    if controls {
        let scale = if nominal > 0. { w / nominal } else { 1. };
        if let Some(t) = m.now() {
            return player_tile(s, w, h, t, scale);
        }
        if preview {
            return player_tile(
                s,
                w,
                h,
                &Item {
                    title: "YouTube Music".into(),
                    artist: t!("music-player").into(),
                    ..Default::default()
                },
                scale,
            );
        }
    }

    if !controls {
        let unit = (w / 166.).min(h / 142.);
        let face = col()
            .size(w, h)
            .center()
            .gap(9. * unit)
            .child(music_mark(unit, 23.))
            .child(label("YouTube Music", 17. * unit, ink(1.)));
        return gesture(face.label(t!("music-open")), unit, |s| s.ytm.launch()).key("ytm-open");
    }
    let face = col()
        .size(w, h - 78. * u)
        .center()
        .gap(9. * u)
        .child(disc(0.56 * u))
        .child(label("YouTube Music", 26. * u, ink(1.)));
    let open = gesture(face.label(t!("music-open")), u, |s| s.ytm.launch()).key("ytm-open");
    col().size(w, h).center().child(open).child(key(
        t!("music-find"),
        w * 0.8,
        68. * u,
        true,
        State::launch,
    ))
}

pub fn icon_button(
    id: &str,
    title: &str,
    d: f32,
    bright: bool,
    action: impl Fn(&mut State) + 'static,
) -> El {
    let sign = icons::symbol(id, d * 0.52, if bright { ink(0.13) } else { ink(0.94) });
    round_button(sign, title, d, bright, action)
}

pub fn round_button(
    sign: El,
    title: &str,
    d: f32,
    bright: bool,
    action: impl Fn(&mut State) + 'static,
) -> El {
    el().size(d, d)
        .radius(d * 0.5)
        .center()
        .fill(if bright { ink(1.) } else { ink(1.).alpha(0.) })
        .child(sign)
        .role("button")
        .clickable()
        .focusable(true)
        .label(title.to_owned())
        .on_press(move |s: &mut Deck| action(&mut s.ytm))
}

pub fn cover(s: &Deck, t: &Item, d: f32, large: bool) -> El {
    let round = if t.artist_page {
        0.5
    } else if large {
        0.036
    } else {
        0.078
    };
    art(s, t, d, round)
}

/// A cover whose corners have the part `round` of its size.
pub fn art(s: &Deck, t: &Item, d: f32, round: f32) -> El {
    let m = &s.ytm;
    let img = m
        .cover
        .as_ref()
        .filter(|_| m.now().is_some_and(|n| n.id == t.id))
        .or_else(|| m.thumbs.get(&t.art));
    let base = el().size(d, d).clip_rounded(d * round);
    if let Some(p) = img {
        base.pixels_fit(p, rune::SurfaceFit::Fill)
    } else {
        base.gradient(ink(0.32), ink(0.21))
            .center()
            .child(icons::symbol("play", d * 0.26, ink(0.65)))
    }
}

pub fn mode_icon(
    s: &Deck,
    glyph: &str,
    name: &str,
    active: bool,
    u: f32,
    run: fn(&mut State),
) -> El {
    let c = if active { charts::accent(s) } else { ink(0.82) };
    let mut b = el()
        .size(68. * u, 68. * u)
        .radius(34. * u)
        .center()
        .hover(ink(0.29))
        .press(ink(0.35))
        .role("button")
        .clickable()
        .focusable(true)
        .label(name.to_string())
        .child(if glyph.starts_with("heart") {
            // Another song, or a rating that was only just looked up, does not pour.
            let song = s.ytm.now().map_or("", |t| t.rating_key());
            let known = s.ytm.ratings.contains_key(song);
            let key = format!("song-{song}-{known}");
            flair::heart(&key, active, 31. * u, ink(0.82), charts::accent(s))
        } else {
            icons::symbol(glyph, 31. * u, c)
        });
    if active && glyph != "heart-filled" {
        b = b.child(
            el().absolute(31. * u, 56. * u)
                .size(6. * u, 6. * u)
                .radius(3. * u)
                .fill(c),
        )
    }
    b.on_press(move |s: &mut Deck| run(&mut s.ytm))
}

/// A song of the queue that can be swiped away.
pub fn song_row(
    i: usize,
    t: &Item,
    face: El,
    size: [f32; 2],
    u: f32,
    fold: flair::Fold,
    gap: f32,
) -> El {
    let place = if fold == flair::Fold::Up {
        "next"
    } else {
        "card"
    };
    let swipe = flair::Swipe {
        key: format!("ytm-{place}-{i}"),
        size,
        radius: 14. * u,
        u,
        fold,
        gap,
        screens: false,
    };
    let id = t.id.clone();
    swipe.row(face, None, &t.title, move |s| s.ytm.drop_queued(i, &id))
}
