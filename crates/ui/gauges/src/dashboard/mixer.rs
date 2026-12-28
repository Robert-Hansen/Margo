//! The volume of every program.
use super::*;

pub fn slider(
    s: &Deck,
    ch: &telemetry::Channel,
    u: f32,
    c: Color,
    preview: bool,
    width: f32,
) -> El {
    let id = ch.id.clone();
    let device = id.starts_with("Output:") || id.starts_with("Input:");
    let tip = s
        .adjusting
        .as_ref()
        .filter(|(key, _)| *key == id)
        .map(|(_, x)| *x);
    let value = tip.unwrap_or(ch.level);
    let height = if device { 54. } else { 38. } * u;
    let y = (68. * u - height) / 2.;
    let x = (width - height) * value;
    let color = if ch.muted { ink(0.52) } else { c };
    let round = if themes::square() { 0. } else { height / 2. };
    let mut bar = el().key(format!("volume-{id}")).size(width, 68. * u);
    if let Some(own) = themes::slider(width, 68. * u, height, x + height / 2., value, color) {
        bar = bar.child(own)
    } else {
        bar = bar
            .child(
                el().absolute(0., y)
                    .size(width, height)
                    .radius(round)
                    .fill(ink(0.36)),
            )
            .child(
                el().absolute(0., y)
                    .size(x + height, height)
                    .radius(round)
                    .gradient(color, color.alpha(0.82)),
            )
            .child(
                el().absolute(x + 3. * u, y + 3. * u)
                    .size(height - 6. * u, height - 6. * u)
                    .radius(round)
                    .shadow(2. * u, 5. * u, ink(0.1).alpha(0.24))
                    .fill(ink(1.)),
            );
    }
    if tip.is_some() && !preview {
        bar = bar.child(flair::bubble(
            &id,
            x + height / 2.,
            width,
            format!("{:.0}%", value * 100.),
            u,
        ));
    }
    if preview {
        return bar;
    }
    bar.cursor(rune::Cursor::ResizeEw)
        .hover(ink(0.6).alpha(0.15))
        .press(ink(0.7).alpha(0.2))
        .feedback()
        .on_drag(move |s: &mut Deck, d, tx| {
            tx.instant();
            if d.cancelled || d.escaped {
                s.adjusting = None;
                return;
            }
            let up = matches!(d.phase, rune::Phase::Up);
            if d.data == 0. && d.dx.hypot(d.dy) > 8. {
                d.data = if d.dy.abs() > d.dx.abs() { -1. } else { 1. };
            }
            if d.data < 0. {
                s.adjusting = None;
                return;
            }
            let level = ((d.x - height / 2.) / (width - height)).clamp(0., 1.);
            flair::drag(&id, d.velocity[0], width);
            if (up || d.data > 0.)
                && let Some(ch) = s.data.channels.iter_mut().find(|x| x.id == id)
                && (up || (level - ch.level).abs() > 0.001)
            {
                ch.level = level;
                if let Some((_, send)) = FEED.get() {
                    let _ = send.send(telemetry::Change::Level(id.clone(), Some(level)));
                }
            }
            s.adjusting = if up { None } else { Some((id.clone(), level)) };
        })
        .touch_drag_axis(true)
}

pub fn arrows(u: f32, c: Color, preview: bool, source: Option<bool>, pages: usize) -> El {
    let mut pair = row()
        .size(150. * u, 68. * u)
        .center()
        .radius(34. * u)
        .fill(ink(0.33))
        .border(0.8 * u, ink(0.405));
    for forward in [false, true] {
        if forward {
            pair = pair.child(el().size(u, 26. * u).fill(ink(0.47)))
        }
        let key = if let Some(input) = source {
            format!("source-{input}-{forward}")
        } else if forward {
            "mixer-next".into()
        } else {
            "mixer-prev".into()
        };
        let b = el()
            .key(key)
            .label(match (source, forward) {
                (Some(true), true) => t!("mixer-next-microphone"),
                (Some(true), false) => t!("mixer-source-previous-microphone"),
                (Some(false), true) => t!("mixer-source-next-output"),
                (Some(false), false) => t!("mixer-source-previous-output"),
                (None, true) => t!("mixer-group-next"),
                (None, false) => t!("mixer-group-previous"),
            })
            .size(74. * u, 68. * u)
            .center()
            .radius(33. * u)
            .hover(ink(0.4))
            .press(ink(0.48))
            .feedback()
            .child(crate::icons::symbol(
                if forward { "right" } else { "left" },
                29. * u,
                c,
            ));
        pair = pair.child(if preview {
            b
        } else {
            gesture(b, u, move |s| {
                if let Some(input) = source {
                    if let Some((_, send)) = FEED.get() {
                        let _ = send.send(telemetry::Change::Cycle { input, forward });
                    }
                } else {
                    s.mixer = (s.mixer + if forward { 1 } else { pages - 1 }) % pages
                }
            })
        })
    }
    pair
}

pub fn channel(
    s: &Deck,
    ch: &telemetry::Channel,
    input: Option<bool>,
    u: f32,
    preview: bool,
    width: f32,
) -> El {
    let c = tint(s);
    let name = ch
        .name
        .split(" (")
        .next()
        .unwrap_or(&ch.name)
        .replace("SteelSeries Sonar - ", "Sonar · ");
    // Beside it are the buttons, or how loud it is.
    let room = width - if input.is_some() { 290. } else { 205. } * u;
    let named = |size: f32, weight: f32, color: Color| {
        charts::whole(&name, size, room, |t, size| {
            typeface(t, size, weight, color)
        })
    };
    let icon = match (input, ch.muted) {
        (Some(true), true) => "mic-off",
        (Some(true), false) => "mic",
        (_, true) => "silent",
        _ => "speaker",
    };
    let mut mute = el()
        .key(format!("mute-{}", ch.id))
        .label(if ch.muted {
            t!("mixer-unmute")
        } else {
            t!("mixer-mute")
        })
        .size(76. * u, 76. * u)
        .radius(38. * u)
        .center()
        .fill(if ch.muted {
            oklcha(0.48, 0.17, 25., 1.)
        } else {
            c.alpha(0.16)
        })
        .press(c.alpha(0.35))
        .feedback()
        .child(crate::icons::symbol(
            icon,
            39. * u,
            if ch.muted { ink(1.) } else { c },
        ));
    if !preview {
        let id = ch.id.clone();
        mute = gesture(mute, u, move |_| {
            if let Some((_, send)) = FEED.get() {
                let _ = send.send(telemetry::Change::Level(id.clone(), None));
            }
        });
    }
    let bar = slider(
        s,
        ch,
        u,
        c,
        preview,
        if input.is_some() {
            width
        } else {
            width - 102. * u
        },
    );
    if let Some(mic) = input {
        let title = if mic {
            t!("mixer-microphone")
        } else {
            t!("mixer-sound-output")
        };
        let title = if ch.muted {
            t!("mixer-title-muted", title = title)
        } else {
            title.into()
        };
        col()
            .gap(4. * u)
            .child(
                row()
                    .w(width)
                    .center_y()
                    .gap(20. * u)
                    .child(mute)
                    .child(
                        col()
                            .gap(2. * u)
                            .child(typeface(title, 22. * u, 500., ink(0.76)))
                            .child(named(29. * u, 570., ink(0.98))),
                    )
                    .child(el().grow(1.))
                    .child(arrows(u, ink(0.96), preview, input, 1)),
            )
            .child(bar)
    } else {
        let value = if ch.muted {
            t!("mixer-muted").into()
        } else {
            format!("{:.0}%", ch.level * 100.)
        };
        row()
            .size(width, 118. * u)
            .center_y()
            .gap(26. * u)
            .child(mute)
            .child(
                col()
                    .child(
                        row()
                            .w(width - 102. * u)
                            .center_y()
                            .justify_between()
                            .child(named(28. * u, 540., ink(0.96)))
                            .child(flair::roll(
                                &format!("level-{}", ch.id),
                                value,
                                studio::font(25. * u, 480.),
                                studio::foreground(ink(0.76)),
                                preview || s.adjusting.is_some(),
                            )),
                    )
                    .child(bar),
            )
    }
}

pub fn device(s: &Deck, u: f32, preview: bool, mic: bool) -> El {
    if let Some(ch) = s
        .data
        .channels
        .iter()
        .find(|ch| ch.id.starts_with(if mic { "Input:" } else { "Output:" }))
    {
        let ch = channel(s, ch, Some(mic), u, preview, 694. * u);
        match s.data.audio_error.filter(|_| !preview) {
            Some(why) => col()
                .center()
                .gap(4. * u)
                .child(ch)
                .child(label(why, 24. * u, ink(0.9))),
            None => ch,
        }
    } else if !s.data.looked.sound {
        crate::weather::waiting(694. * u, u)
    } else {
        let why = s.data.audio_error.unwrap_or(if mic {
            t!("mixer-no-microphone")
        } else {
            t!("mixer-no-output")
        });
        fitted(why, 29. * u, 694. * u, ink(0.76))
    }
}

pub fn audio(s: &Deck, u: f32, preview: bool, width: f32, height: f32, mode: u8) -> El {
    // With apps, the line above them tells it.
    let error = s.data.audio_error.filter(|_| mode == 1 && !preview);
    let devices = u * [0.82, 1., 1.16][s.options.device_size as usize];
    // Makes room for the reason.
    let tight = error.is_some() && 312. * devices + 48. * u > height;
    let devices = devices * if tight { 0.85 } else { 1. };
    let app = u * [0.74, 1., 1.22][s.options.app_size as usize];
    let mut list = col().center().gap(16. * u);
    if mode != 2 {
        for (prefix, mic) in [("Output:", false), ("Input:", true)] {
            let mut slot = el().size(width, 148. * devices).center();
            if let Some(ch) = s.data.channels.iter().find(|ch| ch.id.starts_with(prefix)) {
                slot = slot.child(channel(s, ch, Some(mic), devices, preview, width));
            } else if !s.data.looked.sound {
                slot = slot.child(crate::weather::waiting(width, devices))
            } else {
                slot = slot.child(label(
                    if mic {
                        t!("mixer-no-input")
                    } else {
                        t!("mixer-no-output")
                    },
                    27. * devices,
                    ink(0.76),
                ))
            }
            list = list.child(slot);
        }
        if mode == 1 {
            return list.children(error.map(|why| label(why, 26. * u, ink(0.9))));
        }
        list = list.child(el().size(width, u).fill(ink(0.36)));
    }
    let space = if mode == 2 {
        height - 84. * u
    } else {
        height - 296. * devices - 133. * u
    };
    let count = ((space + 4. * app) / (122. * app)).floor().max(1.) as usize;
    let apps: Vec<_> = s
        .data
        .channels
        .iter()
        .filter(|ch| !ch.id.starts_with("Input:") && !ch.id.starts_with("Output:"))
        .collect();
    let scroll = s.options.scroll;
    let pages = apps.len().div_ceil(count).max(1);
    let page = s.mixer % pages;
    let mut header = row()
        .size(width, 68. * u)
        .center_y()
        .gap(20. * u)
        .child(typeface(
            s.data.audio_error.unwrap_or(t!("mixer-app-mixer")),
            30. * u,
            610.,
            ink(0.96),
        ))
        .child(el().grow(1.));
    if scroll {
        header = header.child(typeface(
            t!("mixer-app-count", count = apps.len()),
            24. * u,
            460.,
            ink(0.72),
        ))
    } else {
        header = header
            .child(typeface(
                format!("{} / {}", page + 1, pages),
                23. * u,
                460.,
                ink(0.72),
            ))
            .child(arrows(u, ink(0.96), preview, None, pages))
    }
    list = list.child(header);
    if apps.is_empty() {
        return list.child(el().size(width, space).center().child(label(
            t!("mixer-no-sessions"),
            26. * u,
            ink(0.7),
        )));
    }
    let mut rows = col().gap(4. * app);
    let scrolling = scroll && !preview;
    let start = if scroll { 0 } else { page * count };
    let item_scale = app;
    for app in apps
        .into_iter()
        .skip(start)
        .take(if scrolling { usize::MAX } else { count })
    {
        rows = rows.child(
            channel(s, app, None, item_scale, preview, width).key(format!("app-{}", app.id)),
        );
    }
    let viewport = col().size(width, space);
    list.child(
        if scrolling {
            viewport
                .key("mixer-list")
                .scroll(rune::ScrollSpec::default())
        } else {
            viewport
        }
        .child(rows),
    )
}
