//! Time, month, daylight and weather.
use super::*;
use crate::weather as kit;

pub fn clock(s: &Deck, u: f32) -> El {
    let now = themes::clock();
    let (format, size) = match (s.options.twelve, s.options.seconds) {
        (false, false) => ("%H:%M", 159.),
        (false, true) => ("%H:%M:%S", 116.),
        (true, false) => ("%I:%M %p", 104.),
        (true, true) => ("%I:%M:%S %p", 87.),
    };
    col()
        .center()
        .gap(8. * u)
        .child(typeface(
            now.format(format).to_string(),
            size * u,
            480.,
            ink(1.),
        ))
        .child(typeface(
            now.written(if s.options.numeric {
                t!("dates-numbers")
            } else {
                t!("dates-long-comma")
            }),
            36. * u,
            500.,
            tint(s),
        ))
}

pub fn daylight(s: &Deck, u: f32, mode: u8) -> El {
    use chrono::Timelike;

    let Some(v) = &s.data.weather else {
        return kit::missing(s, false, 21. * u, 284. * u, u);
    };
    let minutes = |time: &str| {
        chrono::NaiveTime::parse_from_str(time, "%H:%M")
            .map_or_default(|t| t.num_seconds_from_midnight() as f32 / 60.)
    };
    let rise = minutes(&v.rise);
    let set = minutes(&v.set);
    let now = v.clock(themes::clock()).num_seconds_from_midnight() as f32 / 60.;
    let point = |m: f32| {
        let phase = if m < rise {
            (m - rise) / (1440. - set + rise)
        } else if m > set {
            1. + (m - set) / (1440. - set + rise)
        } else {
            (m - rise) / (set - rise).max(1.)
        };
        [
            m / 1440. * 284. * u,
            (44. - 34. * (phase * std::f32::consts::PI).sin()) * u,
        ]
    };
    let c = tint(s);
    let path = (0..=144).map(|i| point(i as f32 * 10.)).collect::<Vec<_>>();
    let [x, y] = point(now);
    let curve = el()
        .size(284. * u, 88. * u)
        .child(el().absolute(0., 44. * u).size(284. * u, u).fill(ink(0.43)))
        .child(
            canvas(Shape::new().stroke_with(path, false, 4. * u, LineCap::Round, c.alpha(0.72)))
                .size(284. * u, 88. * u)
                .absolute(0., 0.),
        )
        .child(
            el().absolute(x - 10. * u, y - 10. * u)
                .size(20. * u, 20. * u)
                .radius(10. * u)
                .fill(ink(1.))
                .border(4. * u, c),
        );
    let (title, time, other) = if mode == 0 {
        (
            t!("weather-sunrise-title"),
            &v.rise,
            t!("weather-sunset-at", time = v.set),
        )
    } else {
        (
            t!("weather-sunset-title"),
            &v.set,
            t!("weather-sunrise-at", time = v.rise),
        )
    };
    col()
        .gap(9. * u)
        .child(
            row()
                .center_y()
                .gap(8. * u)
                .child(icons::symbol("sun", 24. * u, c))
                .child(typeface(title, 19. * u, 640., ink(0.93))),
        )
        .child(typeface(time, 54. * u, 540., ink(1.)))
        .child(curve)
        .child(typeface(other, 21. * u, 520., ink(0.86)))
}

/// The picture for a code of the weather.
fn picture(code: i32, night: bool) -> &'static str {
    match code {
        0 if night => "moon",
        0 => "sun",
        // There is no picture for snow, and rain would be wrong.
        1..=48 | 71..=77 | 85 | 86 => "cloud",
        _ => "rain",
    }
}

pub fn weather(s: &Deck, u: f32, hourly: bool) -> El {
    let c = tint(s);
    let Some(v) = &s.data.weather else {
        return kit::missing(s, false, 27. * u, 600. * u, u);
    };
    let now = v.clock(themes::clock()).format("%H:%M").to_string();
    let condition = match v.code {
        0 => t!("weather-clear"),
        1 | 2 => t!("weather-partly-cloudy"),
        3 => t!("weather-overcast"),
        45 | 48 => t!("weather-fog"),
        51..=57 => t!("weather-drizzle"),
        71..=77 | 85 | 86 => t!("weather-snow"),
        95.. => t!("weather-thunder"),
        _ => t!("weather-rain"),
    };
    // The picture still tells how it was.
    let old = kit::from(s, false);
    let condition = old.as_deref().unwrap_or(condition);
    let temp = |n: i32| {
        if s.options.fahrenheit {
            (n as f32 * 1.8 + 32.).round() as i32
        } else {
            n
        }
    };
    let unit = if s.options.fahrenheit { "°F" } else { "°C" };
    let dim = ink(0.76);
    if hourly && v.hourly.len() == 6 {
        let mut hours = row().w(600. * u).justify_between();
        for (time, t, code) in &v.hourly {
            hours = hours.child(
                col()
                    .w(66. * u)
                    .center()
                    .gap(10. * u)
                    .child(typeface(time, 22. * u, 540., dim))
                    .child(icons::symbol(
                        picture(*code, v.night(time)),
                        36. * u,
                        ink(0.98),
                    ))
                    .child(typeface(format!("{}°", temp(*t)), 24. * u, 600., ink(1.))),
            )
        }
        return col()
            .gap(18. * u)
            .child(
                row()
                    .w(600. * u)
                    .center_y()
                    .justify_between()
                    .child(
                        col()
                            .child(typeface(&s.data.city, 31. * u, 610., ink(1.)))
                            .child(typeface(
                                format!("{}°", temp(v.temp)),
                                74. * u,
                                470.,
                                ink(1.),
                            )),
                    )
                    .child(
                        col()
                            .center()
                            .gap(5. * u)
                            .child(icons::symbol(picture(v.code, v.night(&now)), 41. * u, c))
                            .child(typeface(condition, 24. * u, 600., ink(1.)))
                            .child(typeface(
                                t!("weather-high-low", high = temp(v.high), low = temp(v.low)),
                                22. * u,
                                530.,
                                dim,
                            )),
                    ),
            )
            .child(hours);
    }
    col()
        .center()
        .gap(21. * u)
        .child(
            row()
                .w(620. * u)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(5. * u)
                        .child(typeface(&s.data.city, 36. * u, 580., ink(0.98)))
                        .child(typeface(condition, 29. * u, 460., dim)),
                )
                .child(crate::icons::symbol(
                    picture(v.code, v.night(&now)),
                    76. * u,
                    c,
                ))
                .child(typeface(
                    format!("{}{unit}", temp(v.temp)),
                    88. * u,
                    550.,
                    c,
                )),
        )
        .child(el().size(620. * u, u).fill(ink(0.34)))
        .child(
            row()
                .w(620. * u)
                .center_y()
                .justify_between()
                .child(label(
                    format!("{}°  /  {}°", temp(v.low), temp(v.high)),
                    28. * u,
                    ink(0.92),
                ))
                .child(label(format!("↑ {}    ↓ {}", v.rise, v.set), 28. * u, dim))
                .child(label(t!("weather-kmh", speed = v.wind), 28. * u, dim)),
        )
}
