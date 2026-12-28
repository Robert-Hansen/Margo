pub use margo_ui_now_playing::extras::*;

use super::*;

fn throw(item: layout::Widget, preview: bool) -> margo_ui_dice::Look {
    margo_ui_dice::Look {
        mode: item.mode,
        face: item.face,
        preview,
    }
}

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, preview: bool) -> El {
    let layout::Widget { kind, mode, id, .. } = item;
    let u = (w / 360.).min(h / 270.);
    let c = tint(s);
    let text = |t: &str| label(t, 19. * u, ink(0.79));
    let mut card = col().center().gap(12. * u);
    match kind {
        kinds::SENSOR_LIST => {
            let mut list = devices::catalogue(s);
            match mode {
                1 => list.retain(|v| s.data.gpu_metrics.iter().any(|m| m.key == v.key)),
                2 => list.retain(|v| {
                    matches!(v.key.as_str(), "cpu" | "ram" | "used" | "swap" | "free")
                        || v.key.starts_with("thread-")
                }),
                _ => {}
            }
            if list.is_empty() {
                return card.child(text(t!("sensors-no-readings")));
            }
            let pages = list.len().div_ceil(4);
            let page = s.work.config(id).map_or(0, |v| v.1 as usize) % pages;
            let width = w * 0.93;
            for (i, sensor) in list.iter().skip(4 * page).take(4).enumerate() {
                card = card.child(
                    row()
                        .w(width)
                        .center_y()
                        .justify_between()
                        .child(text(&sensor.short).max_w(width - 132. * u).truncate_fade())
                        .child(updates::value(s, id, i, sensor.display(), 22. * u, c)),
                )
            }
            if pages > 1 {
                card = card.child(text(&format!("{} / {}    ›", page + 1, pages)));
                if !preview {
                    return gesture(card, u, move |s| {
                        s.work.set(id, String::new(), ((page + 1) % pages) as u8);
                    });
                }
            }
            card
        }
        kinds::CHRONOGRAPH => {
            let elapsed = s.tools.elapsed
                + s.tools
                    .running
                    .map_or(Duration::ZERO, |start| start.elapsed());
            let secs = elapsed.as_secs();
            let mut actions = row().gap(14. * u);
            for reset in [false, true] {
                let b = button(
                    if reset {
                        t!("common-reset")
                    } else if s.tools.running.is_some() {
                        t!("common-pause")
                    } else {
                        t!("common-start")
                    },
                    true,
                    u,
                )
                .size(116. * u, sheet::TOUCH * u)
                .radius(26. * u)
                .fill(if reset { ink(0.74) } else { c });
                actions = actions.child(if preview {
                    b
                } else {
                    gesture(b, u, move |s| {
                        if reset {
                            s.tools.elapsed = Duration::ZERO;
                            s.tools.running = None
                        } else if let Some(t) = s.tools.running.take() {
                            s.tools.elapsed += t.elapsed()
                        } else {
                            s.tools.running = Some(Instant::now())
                        }
                        instruments::remember(s);
                        if let Some(control) = &s.controller {
                            let (elapsed, running) = (s.tools.elapsed, s.tools.running);
                            control.update(move |d, _| {
                                d.tools.elapsed = elapsed;
                                d.tools.running = running;
                            });
                        }
                    })
                })
            }
            card.child(text(t!("clock-stopwatch")))
                .child(label(
                    if mode == 1 {
                        format!("{:02}:{:02}", secs / 60, secs % 60)
                    } else {
                        format!(
                            "{:02}:{:02}.{:01}",
                            secs / 60,
                            secs % 60,
                            elapsed.subsec_millis() / 100
                        )
                    },
                    54. * u,
                    ink(0.98),
                ))
                .child(actions)
        }
        kinds::COIN => coin::render(s, id, &throw(item, preview), w, h),
        kinds::AIR if s.data.air.is_none() => weather::missing(s, true, 19. * u, 316. * u, u),
        kinds::AIR => {
            card = card.child(
                text(&t!("weather-air-index", city = s.data.city))
                    .max_w(316. * u)
                    .truncate_fade(),
            );
            if let Some([aqi, pm, coarse]) = s.data.air {
                let value = card.child(label(format!("{aqi:.0}"), 70. * u, c));
                if mode == 1 {
                    return value;
                }
                value
                    .child(text(&t!(
                        "weather-particles",
                        pm = decimal(pm, 1),
                        coarse = decimal(coarse, 1)
                    )))
                    .child(text("µg/m³"))
                    .children(weather::from(s, true).as_deref().map(text))
            } else {
                card
            }
        }
        kinds::TOUCHPAD => pad(w, h, u, preview, mode),
        kinds::KEYBOARD => keyboard(s, w, h, preview, mode),
        kinds::IMAGE | kinds::SLIDESHOW => gallery(s, kind, w, h, u, preview, mode, id),
        kinds::DAYLIGHT => dashboard::daylight(s, u, mode),
        kinds::DICE => dice::render(s, id, &throw(item, preview), w, h),
        kinds::WORLD_CLOCK..=kinds::SCREEN_JUMP => more::draw(s, item, w, h, u, preview),
        kinds::STOCK..=kinds::DEADLINE => work::draw(s, item, w, h, preview),
        kinds::RESOURCE_TRENDS..=kinds::GPU_HEAT => charts::draw(s, kind, w, h, mode),
        kinds::NOW_PLAYING => music::tile(s, w, h, mode),
        voice::KIND => voice::tile(s, w, h, preview),
        kinds::MUSIC => ytm::tile(s, w, h, mode, item.size()[0], preview),
        kinds::FOLDER => folder::draw(s, id, w, h, preview, 3),
        folder::MACRO => folder::macro_tile(s, id, w, h, preview),
        calendar::KIND => work::draw(s, item, w, h, preview),
        timers::KIND => timers::draw(s, id, w, h, preview),
        clipboard::KIND => clipboard::draw(s, id, w, h, preview),
        game::KIND => game::draw(s, w, h, preview),
        links::OBS | links::LIGHTS => links::draw(s, kind, w, h, preview),
        battery::KIND => battery::draw(s, w, h, preview),
        tasks::LIST..=tasks::ICONS => tasks::draw(s, item, w, h, preview),
        ytm::lines::KIND => ytm::lines::tile(s, w, h, preview),
        kinds::TWITCH_LIVE..=kinds::TWITCH_RAID => twitch::draw(s, item, w, h, preview),
        kinds::UNIFI_INTERNET..=kinds::UNIFI_DEVICES => unifi::draw(s, item, w, h, preview),
        kinds::POWER => power::draw(s, item, w, h, preview),
        kinds::LAG => lag::draw(s, item, w, h, preview),
        kinds::RACE => race::draw(s, item, w, h, preview),
        kinds::OWN => own::draw(s, item, w, h, preview),
        kinds::RAIN => rain::draw(s, item, w, h, preview),
        kinds::AGENTS => agents::draw(s, item, w, h, preview),
        kinds::HOUSE => house::draw(s, item, w, h, preview),
        kinds::MESSAGES => messages::draw(s, item, w, h, preview),
        kinds::DAY => day::draw(s, item, w, h, preview),
        kinds::THREADS..=kinds::BATTERY => instruments::draw(s, item, w, h, preview),
        kinds::NOTIFICATIONS => {
            let b = card.child(icons::symbol("notes", 66. * u, c));
            let b = if mode == 0 {
                b.child(text(t!("widgets-notification-center")))
            } else {
                b
            };
            if preview {
                b
            } else {
                gesture(b, u, |_| input::key(input::Key::Notifications))
            }
        }
        _ => el(),
    }
}
