use super::*;
use chrono::{Datelike, Timelike};

pub fn draw(s: &Deck, item: layout::Widget, w: f32, h: f32, u: f32, preview: bool) -> El {
    let layout::Widget {
        kind,
        mode,
        id,
        face,
        ..
    } = item;
    let c = tint(s);
    let n = mode as usize;
    let now = themes::clock();
    let title = |v: &str| label(v, 21. * u, c);
    let big = |v: String| text(v).font(studio::font(54. * u, 550.)).color(ink(0.99));
    let small = |v: String| label(v, 19. * u, ink(0.78));
    let card = col().center().gap(13. * u);
    let value = s.sessions.number(id);
    match kind {
        kinds::WORLD_CLOCK => {
            let zone = now.to_utc() + chrono::Duration::minutes([0, 330, 540][n]);
            if face != 0 {
                return col()
                    .center()
                    .gap(6. * u)
                    .child(title(["UTC", t!("clock-new-delhi"), t!("clock-tokyo")][n]))
                    .child(dashboard::face_at(
                        s,
                        face,
                        w * 0.96,
                        h - 42. * u,
                        true,
                        zone.naive_utc(),
                    ));
            }
            card.child(title(["UTC", t!("clock-new-delhi"), t!("clock-tokyo")][n]))
                .child(big(zone
                    .format(if s.options.twelve {
                        "%I:%M %p"
                    } else {
                        "%H:%M"
                    })
                    .to_string()))
                .child(small(zone.written(t!("dates-short-comma"))))
        }
        kinds::PROGRESS => {
            let day = now.num_seconds_from_midnight() as f32 / 86400.;
            let ratio = match n {
                0 => day,
                1 => (now.weekday().num_days_from_monday() as f32 + day) / 7.,
                _ => {
                    (now.ordinal0() as f32 + day)
                        / if now.date_naive().with_ordinal(366).is_some() {
                            366.
                        } else {
                            365.
                        }
                }
            };
            let name = [
                t!("clock-day-progress"),
                t!("clock-week-progress"),
                t!("clock-year-progress"),
            ][n];
            if face == 1 {
                let d = w.min(h) * 0.94;
                return faces::ring(
                    s,
                    d,
                    &ratio.into(),
                    col()
                        .center()
                        .gap(d * 0.025)
                        .child(label(name, d * 0.078, c))
                        .child(label(
                            format!("{}%", decimal(ratio * 100., 1)),
                            d * 0.156,
                            ink(1.),
                        )),
                );
            }
            if face == 2 {
                return card
                    .child(title(name))
                    .child(big(format!("{}%", decimal(ratio * 100., 1))))
                    .child(faces::segments(s, w * 0.9, 48. * u, &ratio.into()));
            }
            card.child(title(name))
                .child(big(format!("{}%", decimal(ratio * 100., 1))))
                .child(
                    el().size(272. * u, 14. * u)
                        .radius(7. * u)
                        .fill(ink(0.36))
                        .child(el().size(272. * u * ratio, 14. * u).radius(7. * u).fill(c)),
                )
        }
        kinds::COUNTDOWN => {
            let now = now.naive_local();
            let date = now.date();
            let next = match n {
                0 => date.succ_opt().unwrap(),
                1 => {
                    date + chrono::Duration::days(7 - date.weekday().num_days_from_monday() as i64)
                }
                _ => chrono::NaiveDate::from_ymd_opt(date.year() + 1, 1, 1).unwrap(),
            };
            let left = (next.and_hms_opt(0, 0, 0).unwrap() - now).num_seconds();
            let name = [
                t!("clock-until-midnight"),
                t!("clock-until-monday"),
                t!("clock-until-new-year"),
            ][n];
            if face != 0 {
                let t = left.max(0) as u64;
                let parts = if t >= 86400 {
                    [
                        (t / 86400, t!("clock-days")),
                        (t / 3600 % 24, t!("clock-hours")),
                        (t / 60 % 60, t!("clock-min")),
                    ]
                } else {
                    [
                        (t / 3600, t!("clock-hours")),
                        (t / 60 % 60, t!("clock-min")),
                        (t % 60, t!("clock-sec")),
                    ]
                };
                return faces::duration(s, face, name, &parts, w, h);
            }
            card.child(title(name)).child(big(if left >= 86400 {
                t!(
                    "common-days-hours",
                    days = left / 86400,
                    hours = left / 3600 % 24
                )
            } else {
                format!("{:02}:{:02}:{:02}", left / 3600, left / 60 % 60, left % 60)
            }))
        }
        kinds::COUNTER => {
            let mut controls = row().gap(10. * u);
            for (key, factor) in [("−", -1), (t!("common-reset"), 0), ("+", 1)] {
                let b = el()
                    .size(90. * u, sheet::TOUCH * u)
                    .radius(18. * u)
                    .fill(ink(0.32))
                    .center()
                    .child(label(key, 20. * u, ink(0.98)));
                controls = controls.child(if preview {
                    b
                } else if factor == 0 {
                    // A count of a whole day is gone too easily with one tap.
                    flair::hold(
                        gesture(b, u, move |s| s.sessions.hint(id)),
                        &format!("counter-reset-{id}"),
                        18. * u,
                        move |s| instruments::Sessions::set_number(s, id, 0),
                    )
                } else {
                    gesture(b, u, move |s| {
                        let v = s.sessions.number(id) + factor * [1, 5, 10][n];
                        instruments::Sessions::set_number(s, id, v.clamp(-9999, 9999));
                    })
                })
            }
            let hinted = !preview && s.sessions.hinted(id);
            card.child(title(if hinted {
                t!("common-hold-to-reset")
            } else {
                t!("widgets-counter")
            }))
            .child(big(value.to_string()))
            .child(controls)
        }
        kinds::MUTE | kinds::SWITCH_AUDIO => {
            let mic = n == 0;
            let device = s
                .data
                .channels
                .iter()
                .find(|ch| ch.id.starts_with(if mic { "Input:" } else { "Output:" }));
            let Some(ch) = device else {
                if !s.data.looked.sound {
                    return weather::waiting(315. * u, u);
                }
                let why = s.data.audio_error;
                return card.child(small(why.unwrap_or(t!("mixer-device-unavailable")).into()));
            };
            let mute = kind == kinds::MUTE;
            let name = if mic {
                t!("mixer-microphone")
            } else {
                t!("mixer-output")
            };
            let icon = if mute {
                match (mic, ch.muted) {
                    (true, false) => "mic",
                    (true, true) => "mic-off",
                    (false, true) => "silent",
                    _ => "speaker",
                }
            } else {
                "right"
            };
            let note = if let Some(why) = s.data.audio_error.filter(|_| !preview) {
                why.into()
            } else if mute {
                if ch.muted {
                    t!("mixer-tap-to-unmute").into()
                } else {
                    t!("mixer-tap-to-mute").into()
                }
            } else {
                ch.name.replace("SteelSeries Sonar - ", "")
            };
            let face = card
                .child(title(if mute {
                    name
                } else if mic {
                    t!("mixer-next-microphone")
                } else {
                    t!("mixer-next-output")
                }))
                .child(
                    el().size(100. * u, 100. * u)
                        .center()
                        .radius(50. * u)
                        .fill(c.alpha(0.2))
                        .child(icons::symbol(icon, 53. * u, c)),
                )
                .child(charts::whole(&note, 19. * u, w * 0.94, |t, size| {
                    label(t, size, ink(0.78))
                }));
            let channel = ch.id.clone();
            if preview {
                face
            } else {
                gesture(face, u, move |_| {
                    if let Some((_, send)) = FEED.get() {
                        let _ = send.send(if mute {
                            telemetry::Change::Level(channel.clone(), None)
                        } else {
                            telemetry::Change::Cycle {
                                input: mic,
                                forward: true,
                            }
                        });
                    }
                })
            }
        }
        kinds::WIND => {
            let Some(v) = &s.data.weather else {
                return weather::missing(s, false, 19. * u, 315. * u, u);
            };
            let speed = v.wind as f32 * [1., 0.621371, 1. / 3.6][n];
            card.child(
                title(&t!("weather-wind-in", city = s.data.city))
                    .max_w(315. * u)
                    .truncate_fade(),
            )
            .child(big(decimal(speed, 1)))
            .child(small(["km/h", "mph", "m/s"][n].into()))
            .children(weather::from(s, false).map(small))
        }
        kinds::UPTIME => {
            let secs = System::uptime();
            if face != 0 {
                let parts = match n {
                    0 => vec![
                        (secs / 3600, t!("clock-hours")),
                        (secs / 60 % 60, t!("clock-min")),
                    ],
                    1 => vec![
                        (secs / 86400, t!("clock-days")),
                        (secs / 3600 % 24, t!("clock-hours")),
                    ],
                    _ => vec![(secs / 60, t!("clock-min")), (secs % 60, t!("clock-sec"))],
                };
                return faces::duration(s, face, t!("clock-uptime"), &parts, w, h);
            }
            card.child(title(t!("clock-uptime"))).child(big(match n {
                0 => t!(
                    "common-hours-minutes-short",
                    hours = secs / 3600,
                    minutes = format!("{:02}", secs / 60 % 60)
                ),
                1 => t!(
                    "common-days-hours",
                    days = secs / 86400,
                    hours = secs / 3600 % 24
                ),
                _ => t!("common-minutes-short", count = secs / 60),
            }))
        }
        kinds::SCREEN_JUMP => {
            let p = match n {
                0 => (s.page + 1) % s.layouts.len(),
                1 => (s.page + s.layouts.len() - 1) % s.layouts.len(),
                _ => 0,
            };
            let face = card
                .child(title(
                    [
                        t!("common-next-screen"),
                        t!("commands-screen-before"),
                        t!("screens-home"),
                    ][n],
                ))
                .child(icons::symbol(
                    if n == 0 { "right" } else { "left" },
                    67. * u,
                    c,
                ))
                .child(small(display_name(s, p)).max_w(275. * u).truncate_fade());
            if preview {
                face
            } else {
                gesture(face, u, move |s| {
                    change_screen(s, p);
                    s.swipe.position(p, 0., Some(0.));
                })
            }
        }
        _ => el(),
    }
}
