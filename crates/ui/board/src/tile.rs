use super::*;

pub fn tile(
    s: &Deck,
    i: usize,
    k: usize,
    u: f32,
    w: f32,
    h: f32,
    preview: bool,
    style: u8,
    mode: u8,
    id: u64,
) -> El {
    let tint = tint(s);
    let mut card = col()
        .size(w, h)
        .center()
        .gap(15. * u)
        .key(format!("slot{i}"));

    let big = |v: String| text(v).font(studio::font(67. * u, 510.)).color(ink(0.99));
    let turn = |v: String| {
        let font = studio::font(67. * u, 510.);
        flair::roll(&format!("tile-{i}-{k}"), v, font, ink(0.99), preview)
    };
    let small = |v: String| text(v).font(studio::font(19. * u, 490.)).color(ink(0.77));
    let now = themes::clock();
    if k == 0 {
        return card.child(dashboard::face(s, style, w, h, true));
    }
    if k == 3 {
        return card.child(dashboard::device(
            s,
            (w / 744.).min(h / 205.),
            preview,
            mode == 1,
        ));
    }
    if matches!(
        k,
        kinds::PROCESSOR | kinds::MEMORY | kinds::FOCUS | kinds::LAUNCH | kinds::SYSTEM
    ) {
        card = card.child(label(language::text(TYPES[k]), 20. * u, tint))
    }

    match k {
        kinds::PROCESSOR => {
            let mut chart = el().size(288. * u, 76. * u);
            for y in [0., 37., 75.] {
                chart = chart.child(
                    el().absolute(0., y * u)
                        .size(288. * u, u)
                        .fill(ink(1.).alpha(0.10)),
                );
            }
            for (i, pair) in s.history.as_chunks::<2>().0.iter().enumerate() {
                let load = charts::motion::glide(s, ("cpu", i), f32::midpoint(pair[0], pair[1]));
                let bar = el().radius(4. * u).fill(charts::accent(s));
                chart = chart.child(load.rect(bar, move |v| {
                    let bar = if mode == 0 { 3. + v[0] * 0.72 } else { 8. };
                    let y = if mode == 0 {
                        76. - bar
                    } else {
                        68. - v[0] * 0.68
                    };
                    [i as f32 * 24. * u, y * u, 17. * u, bar * u]
                }))
            }
            card.child(turn(format!("{:.0}%", s.history[23])))
                .child(chart)
        }
        kinds::MEMORY => {
            let memory = dashboard::memory(s);
            let (used, total) = (memory.used as f64, memory.total.max(1) as f64);
            let fraction = (used / total) as f32;
            card.child(big(if mode == 0 {
                format!("{:.0}%", fraction * 100.)
            } else {
                t!("common-gib", amount = decimal(used / 1073741824., 1))
            }))
            .child(
                el().size(276. * u, 14. * u)
                    .radius(7. * u)
                    .fill(ink(0.36))
                    .child(
                        charts::motion::glide(s, "ram", fraction)
                            .rect(el().radius(7. * u).fill(tint), move |v| {
                                [0., 0., 276. * v[0] * u, 14. * u]
                            }),
                    ),
            )
            .child(small(t!(
                "sensors-memory-of",
                used = decimal(used / 1073741824., 1),
                total = decimal(total / 1073741824., 1)
            )))
        }
        kinds::TRANSPORT => {
            let mut keys = row().center().gap(12. * u);
            for (icon, key) in [("back", 177), ("play", 179), ("next", 176)] {
                let primary = key == 179;
                let size = if primary { 104. } else { 80. } * u;
                keys = keys.child(gesture(
                    el().center()
                        .label(match key {
                            177 => t!("media-previous-track"),
                            179 => t!("media-play-or-pause"),
                            _ => t!("common-next-track"),
                        })
                        .size(size, size)
                        .radius(size / 2.)
                        .fill(if primary { ink(0.97) } else { ink(0.29) })
                        .press(tint)
                        .feedback()
                        .child(icons::symbol(
                            icon,
                            41. * u,
                            if primary { ink(0.16) } else { ink(0.98) },
                        )),
                    u,
                    move |_| media(key),
                ))
            }
            if mode == 0 {
                card.child(keys).child(small(t!("media-controls").into()))
            } else {
                card.child(keys)
            }
        }
        kinds::FOCUS => {
            let duration = [1500, 300, 3000][mode as usize];
            let state = s.sessions.0.lock().unwrap().get(&id).cloned();
            let state = state.unwrap_or_default();
            let secs = state.left(duration, timers::stamp());
            card.child(turn(format!("{:02}:{:02}", secs / 60, secs % 60)))
                .child(gesture(
                    flair::progress(
                        &format!("timer{i}"),
                        match state.until {
                            None => t!("common-start"),
                            Some(_) if secs > 0 => t!("clock-tap-to-reset"),
                            Some(_) => t!("timers-again"),
                        },
                        (state.until.is_some() && secs > 0)
                            .then_some(1. - secs as f32 / duration as f32),
                        tint,
                        u,
                    )
                    .h(sheet::TOUCH * u)
                    .radius(28. * u)
                    .key(format!("timer{i}")),
                    u,
                    move |s: &mut Deck| {
                        let mut all = s.sessions.0.lock().unwrap();
                        all.entry(id)
                            .or_default()
                            .count_down(duration, timers::stamp());
                        drop(all);
                        instruments::remember(s)
                    },
                ))
        }
        kinds::CALENDAR => {
            if mode == 1 {
                return months::draw(s, id, card, u, preview);
            }
            let mut week = row().gap(3. * u);
            for n in 0..7 {
                let d = now.date_naive() + chrono::Duration::days(n);
                let color = if n == 0 { ink(0.14) } else { ink(0.94) };
                week = week.child(
                    col()
                        .size(43. * u, 83. * u)
                        .center()
                        .gap(10. * u)
                        .radius(22. * u)
                        .fill(if n == 0 { tint } else { ink(0.14).alpha(0.) })
                        .child(label(d.written("%a"), 15. * u, color))
                        .child(label(d.format("%d").to_string(), 21. * u, color)),
                )
            }
            card.child(label(
                now.written(t!("dates-month-year")),
                32. * u,
                ink(0.98),
            ))
            .child(week)
        }
        kinds::LAUNCH => {
            let mut apps = row().gap(8. * u);
            for (program, icon, name) in [
                ("Notes", "notes", t!("folder-notes")),
                ("Calc", "calc", t!("folder-calculator")),
                ("Files", "files", t!("folder-files")),
            ] {
                if mode == 1 && program == "Calc" {
                    continue;
                }
                apps = apps.child(gesture(
                    col()
                        .label(name)
                        .size(96. * u, 106. * u)
                        .center()
                        .gap(10. * u)
                        .radius(22. * u)
                        .fill(ink(0.29))
                        .press(ink(0.4))
                        .feedback()
                        .child(icons::symbol(icon, 42. * u, tint))
                        .child(label(name, small_enough(name, 16. * u, 90. * u), ink(0.96))),
                    u,
                    move |s: &mut Deck| {
                        if platform::launch(program).is_err() {
                            // A macro tells it the same way, and `folder::tick` clears both.
                            let why = t!("folder-launch-failed");
                            s.folder.failed = Some((id, Instant::now(), why))
                        }
                    },
                ))
            }
            let failed = s.folder.failed.filter(|v| v.0 == id && !preview);
            card.child(apps)
                .children(failed.map(|(_, _, why)| small(why.into())))
        }
        _ => card
            .child(label(
                match cores().filter(|_| mode != 0) {
                    Some(count) => t!("sensors-cores", count = count),
                    // Some systems only tell the threads.
                    None => t!("sensors-threads", count = s.sys.cpus().len()),
                },
                43. * u,
                ink(0.98),
            ))
            .child(small(t!(
                "sensors-uptime",
                hours = System::uptime() / 3600,
                minutes = System::uptime() / 60 % 60
            ))),
    }
}

/// The cores of the processor, which are only asked for once.
fn cores() -> Option<usize> {
    static CORES: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CORES.get_or_init(System::physical_core_count)
}

pub fn confirm_remove(s: &mut Deck, p: usize) {
    if s.layouts.len() > 1 && p < s.layouts.len() {
        s.remove = Some(p)
    }
}

pub fn add_screen(s: &mut Deck) {
    s.remove = None;
    s.names
        .push(s.names.iter().copied().max().unwrap_or(2).max(2) + 1);
    let p = s.layouts.len();
    s.layouts.push(Vec::new());
    s.sidebar.titles.push(String::new());
    s.swipe = Swipe::new(p + 1);
    s.panel = 2 + p;
    select_page(s, p);
    save(s)
}

#[cfg(test)]
mod tests;
