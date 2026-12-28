//! The hours and days ahead, and a clock of dots.
use super::*;
use chrono::{Datelike, Timelike};

pub fn temperature(p: &Part) -> El {
    let Part {
        s,
        n,
        width,
        u,
        c,
        white,
        muted,
        ..
    } = *p;
    let Some(v) = s.data.weather.as_ref().filter(|v| v.hourly.len() == 6) else {
        return weather::missing(s, false, 19. * u, width, u);
    };
    let old = weather::from(s, false);
    let low = v.hourly.iter().map(|v| v.1).min().unwrap_or(0);
    let high = v.hourly.iter().map(|v| v.1).max().unwrap_or(0);
    let mut hours = row().gap(4. * u);
    for (i, (hour, t, _)) in v.hourly.iter().enumerate() {
        let h = 30. + 60. * (t - low) as f32 / (high - low).max(1) as f32;
        let temp = if n == 1 {
            (*t as f32 * 1.8 + 32.).round() as i32
        } else {
            *t
        };
        hours = hours.child(
            col()
                .w((width - 20. * u) / 6.)
                .center()
                .gap(8. * u)
                .child(label(format!("{temp}°"), 19. * u, white))
                .child(
                    el().size(width / 12., 94. * u).child(
                        el().absolute(0., (94. - h) * u)
                            .size(width / 12., h * u)
                            .radius(8. * u)
                            .fill(c.alpha(if i == 0 { 1. } else { 0.6 })),
                    ),
                )
                .child(label(
                    hour.chars().take(2).collect::<String>(),
                    18. * u,
                    muted,
                )),
        )
    }
    p.card()
        .child(
            p.head(&format!(
                "{} · {}",
                old.as_deref().unwrap_or(&s.data.city),
                if n == 1 { "°F" } else { "°C" }
            ))
            .max_w(width)
            .truncate_fade(),
        )
        .child(hours)
}

pub fn week(p: &Part) -> El {
    let Part {
        n,
        width,
        height,
        u,
        c,
        white,
        muted,
        ..
    } = *p;
    let now = themes::clock();
    let date = now.date_naive();
    let today = match n {
        0 => date.weekday().num_days_from_monday(),
        1 => date.weekday().num_days_from_sunday(),
        _ => 0,
    };
    let mut days = row().gap(4. * u);
    for i in 0..7 {
        let d = date + chrono::Duration::days(i as i64 - today as i64);
        let active = i == today;
        days = days.child(
            col()
                .size((width - 24. * u) / 7., height - 154. * u)
                .radius(17. * u)
                .center()
                .gap(8. * u)
                .fill(if active { c } else { ink(0.29) })
                .child(label(
                    d.written("%a"),
                    15. * u,
                    if active { ink(0.15) } else { muted },
                ))
                .child(label(
                    d.day().to_string(),
                    22. * u,
                    if active { ink(0.15) } else { white },
                )),
        )
    }
    p.card()
        .child(p.head(&t!("calendar-week", week = date.iso_week().week())))
        .child(p.main(date.written(t!("dates-day-month-short"))))
        .child(days)
}

pub fn binary_clock(p: &Part) -> El {
    let Part { n, u, c, .. } = *p;
    let now = themes::clock();
    let time = now
        .format(if n == 1 { "%I%M%S" } else { "%H%M%S" })
        .to_string();
    let mut digits = row().gap(8. * u);
    for (i, b) in time.bytes().enumerate() {
        let mut digit = col().gap(7. * u).center();
        for mask in [8, 4, 2, 1] {
            digit = digit.child(
                el().size(29. * u, 29. * u)
                    .radius(9. * u)
                    .fill(if (b - b'0') & mask != 0 { c } else { ink(0.32) }),
            )
        }
        if n != 2 {
            digit = digit.child(p.note((b as char).to_string()))
        }
        if i == 2 || i == 4 {
            digits = digits.child(el().w(10. * u))
        }
        digits = digits.child(digit)
    }
    p.card()
        .child(p.head(if n == 1 {
            if now.hour() < 12 {
                t!("clock-binary-am")
            } else {
                t!("clock-binary-pm")
            }
        } else {
            t!("widgets-binary-clock")
        }))
        .child(digits)
}
