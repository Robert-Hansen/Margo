//! The next events from a calendar address in the iCal format, as Google, Outlook and
//! others offer it. Repeating events and time zones are worked out here.
pub use margo_ui_gauges::calendar::*;

use super::*;
use chrono::{DateTime, TimeZone};
use std::collections::HashSet;

/// How early a meeting is announced, in minutes. The first one is the standard.
const EARLY: [i64; 4] = [5, 0, 1, 10];

fn local(stamp: i64) -> DateTime<Local> {
    Local
        .timestamp_opt(stamp, 0)
        .earliest()
        .unwrap_or_else(Local::now)
}

/// "Tomorrow · 14:00–15:00 · Room 2", and whether it is going on now.
pub fn when(row: &Row, now: i64) -> Option<(String, bool)> {
    let start: i64 = row.1.parse().ok()?;
    let mut more = row.2.splitn(4, '|');
    let end: i64 = more.next()?.parse().ok()?;
    let whole = more.next()? == "1";
    let place = more.nth(1).unwrap_or_default();
    let place = if place.starts_with("https://") {
        t!("calendar-online")
    } else {
        place
    };
    if end.max(start + 60) <= now {
        return None;
    }
    let running = start <= now;
    let (from, to) = (local(start), local(end));
    let today = local(now).date_naive();
    let day = match (from.date_naive() - today).num_days() {
        ..=0 => t!("dates-today").into(),
        1 => t!("dates-tomorrow").into(),
        2..=6 => from.written("%A"),
        _ => from.written(t!("dates-short")),
    };
    let mut text = if whole {
        day
    } else if running {
        t!("calendar-until", time = to.format("%H:%M").to_string())
    } else if end > start && to.date_naive() == from.date_naive() {
        format!("{day}  {}–{}", from.format("%H:%M"), to.format("%H:%M"))
    } else {
        format!("{day}  {}", from.format("%H:%M"))
    };
    if !place.is_empty() {
        text = format!("{text}  ·  {place}")
    }
    Some((text, running && !whole))
}

fn sample(now: i64) -> Vec<Row> {
    [
        ("Team meeting", -600, 1800, "Room 2"),
        ("Dentist", 7200, 2700, ""),
        ("Dinner with Sam", 90_000, 7200, "Harbour 12"),
        ("Pick up the parcel", 180_000, 0, ""),
        ("Holiday starts", 500_000, 3600, ""),
    ]
    .iter()
    .map(|(name, at, length, place)| {
        let start = now + at;
        (
            name.to_string(),
            start.to_string(),
            format!("{}|0||{place}", start + length),
        )
    })
    .collect()
}

/// Made up events, for films.
#[cfg(debug_assertions)]
pub fn show() -> Vec<Row> {
    sample(themes::clock().timestamp())
}

/// A meeting that begins soon.
#[derive(Clone, PartialEq, Debug)]
pub struct Alert {
    title: String,
    start: i64,
    link: String,
}

/// The next meeting to announce, if it was not dismissed.
pub fn due(rows: &[Row], early: i64, now: i64, seen: &HashSet<(String, i64)>) -> Option<Alert> {
    rows.iter().find_map(|r| {
        let start: i64 = r.1.parse().ok()?;
        let mut more = r.2.splitn(4, '|').skip(1);
        if more.next()? == "1" || early == 0 {
            return None;
        }
        let key = (r.0.clone(), start);
        // It stays for a moment after the start, for people who are late.
        let soon = (start - early * 60..start + 120).contains(&now);
        (soon && !seen.contains(&key)).then(|| Alert {
            title: key.0,
            start,
            link: more.next().unwrap_or_default().into(),
        })
    })
}

pub fn alert(s: &Deck) -> Option<Alert> {
    let now = Local::now().timestamp();
    s.layouts
        .iter()
        .flatten()
        .filter(|r| r.kind == KIND)
        .find_map(|r| {
            let (rows, choice) = s.work.readings(r.id)?;
            let early = EARLY[choice.min(3) as usize];
            due(&rows, early, now, &s.bells.lock().unwrap().seen)
        })
}

fn dismiss(s: &mut Deck, a: &Alert) {
    let mut bells = s.bells.lock().unwrap();
    let now = Local::now().timestamp();
    bells.seen.retain(|v| v.1 > now - 86_400);
    bells.seen.insert((a.title.clone(), a.start));
}

/// The announcement at the top of the display.
pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let a = alert(s)?;
    let u = layout::unit(w, h).max(0.5);
    let left = a.start - Local::now().timestamp();
    let time = match left {
        ..=0 => t!("calendar-starts-now").into(),
        n => t!("calendar-starts-in", count = (n + 59) / 60),
    };
    let button = |name: &str, key: &str, fill| {
        el().key(key.to_owned())
            .size(220. * u, 96. * u)
            .center()
            .radius(28. * u)
            .fill(fill)
            .hover(ink(0.6).alpha(0.14))
            .press(ink(0.6).alpha(0.3))
            .role("button")
            .label(name.to_owned())
            .cursor(rune::Cursor::Pointer)
            .child(label(name, 32. * u, themes::over(fill)))
    };
    let joins = !a.link.is_empty();
    // The buttons go below the text where there is no room beside it.
    let narrow = w < 1300. * u;
    let (cw, ch) = if narrow {
        (w - 44. * u, 270. * u)
    } else {
        (1280. * u, 150. * u)
    };
    let beside = match (narrow, joins) {
        (true, _) => 0.,
        (_, true) => 480.,
        _ => 246.,
    };
    let room = cw - (86. + beside) * u;
    let mut keys = row().gap(18. * u);
    let line = if narrow {
        col().py(20. * u)
    } else {
        row().center_y()
    }
    .key("meeting-alert")
    .absolute((w - cw) / 2., 22. * u)
    .size(cw, ch)
    .px(30. * u)
    .gap(18. * u)
    .radius(40. * u)
    .fill(ink(0.18).alpha(1.))
    .border(2. * u, ink(0.42))
    .transition(rune::Transition::opacity())
    .child(
        col()
            .w(room)
            .gap(6. * u)
            .child(
                label(&a.title, 38. * u, ink(1.))
                    .max_w(room)
                    .truncate_fade(),
            )
            .child(label(
                format!("{time}  ·  {}", local(a.start).format("%H:%M")),
                27. * u,
                tint(s),
            )),
    )
    .child(el().grow(1.));
    if joins {
        let a = a.clone();
        keys = keys.child(
            button(t!("calendar-join"), "meeting-join", blue()).on_press(
                move |s: &mut Deck, tx: &mut Tx| {
                    platform::open_link(&a.link);
                    dismiss(s, &a);
                    tx.animated()
                },
            ),
        )
    }
    Some(line.child(keys.child(
        button(t!("prefs-dismiss"), "meeting-dismiss", ink(0.34)).on_press(
            move |s: &mut Deck, tx: &mut Tx| {
                dismiss(s, &a);
                tx.animated()
            },
        ),
    )))
}

pub fn settings(s: &Deck, id: u64, k: &Kit) -> El {
    let choice = s.work.config(id).map_or(0, |v| v.1).min(3) as usize;
    // Shown in order of time, kept in the order of `EARLY`.
    const ORDER: [u8; 4] = [1, 2, 0, 3];
    let [one, five, ten] = [1, 5, 10].map(|n| t!("common-minutes-short", count = n));
    setting(
        t!("calendar-announce"),
        t!("calendar-announce-help"),
        controls::choice_action(
            k,
            "calendar-alert",
            &[t!("common-off"), &one, &five, &ten],
            ORDER
                .iter()
                .position(|n| *n as usize == choice)
                .unwrap_or(0),
            move |s, n| {
                let source = s.work.config(id).map_or_default(|v| v.0);
                s.work.keep(id, source, ORDER[n]);
                save(s)
            },
        ),
    )
}

pub fn alert_scene(s: &mut Deck) {
    timers::scene(s);
    let id = s.layouts[0]
        .iter()
        .find(|r| r.kind == KIND)
        .map_or(0, |r| r.id);
    let start = Local::now().timestamp() + 280;
    let more = format!("{}|0|https://meet.google.com/abc|", start + 1800);
    s.work
        .put_readings(id, vec![("Team meeting".into(), start.to_string(), more)]);
}

/// `problem` says why there are no events, if something is wrong.
pub fn draw(s: &Deck, rows: &[Row], problem: Option<&str>, w: f32, h: f32, preview: bool) -> El {
    let now = themes::clock();
    let stamp = now.timestamp();
    let example;
    let rows = if preview && rows.is_empty() {
        example = sample(stamp);
        &example
    } else {
        rows
    };
    let u = (w / 350.).min(h / 232.).min(1.35);
    let inner = w - 30. * u;
    let head = row()
        .w(inner)
        .h(42. * u)
        .center_y()
        .justify_between()
        .child(label(now.written("%A"), 27. * u, tint(s)))
        .child(label(
            now.written(t!("dates-day-month")),
            22. * u,
            ink(0.86),
        ));
    let mut list = col().w(inner).gap(6. * u);
    let fits = (((h - 58. * u) / (64. * u)).floor() as usize).max(1);
    let upcoming: Vec<_> = rows
        .iter()
        .filter_map(|r| Some((&r.0, when(r, stamp)?)))
        .take(fits)
        .collect();
    if upcoming.is_empty() {
        let text = problem.unwrap_or(t!("calendar-nothing"));
        for line in work::wrapped(text, (inner / (12. * u)) as usize, 3) {
            list = list.child(label(line, 21. * u, ink(0.84)))
        }
    }
    for (title, (time, running)) in upcoming {
        let color = if running { tint(s) } else { ink(0.55) };
        list = list.child(
            row()
                .size(inner, 58. * u)
                .center_y()
                .gap(13. * u)
                .child(el().size(5. * u, 46. * u).radius(2.5 * u).fill(color))
                .child(
                    col()
                        .gap(2. * u)
                        .child(fitted(title, 23. * u, inner - 20. * u, ink(1.)))
                        .child(fitted(
                            &time,
                            18. * u,
                            inner - 20. * u,
                            if running { tint(s) } else { ink(0.8) },
                        )),
                ),
        )
    }
    col().size(w, h).center().child(
        col()
            .size(inner, h - 12. * u)
            .gap(4. * u)
            .child(head)
            .child(list),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    fn at(text: &str) -> i64 {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M")
            .unwrap()
            .and_utc()
            .timestamp()
    }

    fn calendar(events: &str) -> String {
        format!(
            "BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:W. Europe Standard Time\r\nBEGIN:STANDARD\r\nDTSTART:16010101T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10\r\nEND:STANDARD\r\nBEGIN:DAYLIGHT\r\nDTSTART:16010101T020000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n{events}END:VCALENDAR\r\n"
        )
    }

    #[test]
    fn finds_the_link_to_join() {
        let link = |text: &str| address(text, false);
        assert_eq!(
            link("Hi\\nJoin: https://us02web.zoom.us/j/12?pwd=a\\nBye").unwrap(),
            "https://us02web.zoom.us/j/12?pwd=a"
        );
        assert_eq!(
            link("Agenda https://docs.a.com/x <https://teams.microsoft.com/l/meet\\,up>").unwrap(),
            "https://teams.microsoft.com/l/meet,up"
        );
        for bad in [
            "https://notzoom.us/j/1",
            "https://zoom.us@evil.com/j",
            "https://zoom.us.evil.com/",
            "http://zoom.us/j/1",
            "Room 2",
        ] {
            assert_eq!(link(bad), None, "{bad}");
        }
        let event = "BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Call\r\nDTSTART:20260601T100000Z\r\nLOCATION:Room | 2\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/abc\r\nEND:VEVENT\r\n";
        let rows = parse(&calendar(event), at("2026-06-01 09:00")).unwrap();
        assert!(
            rows[0]
                .2
                .ends_with("|0|https://meet.google.com/abc|Room | 2")
        );
        let (text, _) = when(&rows[0], at("2026-06-01 09:00")).unwrap();
        assert!(text.ends_with("Room | 2"));
        let mut seen = HashSet::new();
        let start = at("2026-06-01 10:00");
        assert!(due(&rows, 5, start - 301, &seen).is_none());
        let alert = due(&rows, 5, start - 300, &seen).unwrap();
        assert_eq!(alert.link, "https://meet.google.com/abc");
        assert!(due(&rows, 0, start - 60, &seen).is_none());
        assert!(due(&rows, 5, start + 120, &seen).is_none());
        seen.insert((alert.title, start));
        assert!(due(&rows, 5, start, &seen).is_none());
    }

    #[test]
    fn words_for_the_time() {
        let now = Local
            .with_ymd_and_hms(2026, 6, 10, 9, 0, 0)
            .unwrap()
            .timestamp();
        let row = |start: i64, length: i64, whole: u8, place: &str| {
            let from = now + start;
            when(
                &(
                    "a".into(),
                    from.to_string(),
                    format!("{}|{whole}||{place}", from + length),
                ),
                now,
            )
        };
        assert_eq!(row(3600, 1800, 0, "").unwrap().0, "Today  10:00–10:30");
        assert_eq!(
            row(90_000, 0, 0, "Bar").unwrap().0,
            "Tomorrow  10:00  ·  Bar"
        );
        assert_eq!(
            row(-600, 1800, 0, "").unwrap(),
            ("Now, until 09:20".into(), true)
        );
        assert_eq!(row(-32_400, 86_400, 1, "").unwrap().0, "Today");
        assert!(row(-7200, 3600, 0, "").is_none());
        assert!(parse("<html></html>", now).is_none());
        assert_eq!(
            parse(&calendar(""), now).unwrap(),
            [] as [(
                std::string::String,
                std::string::String,
                std::string::String
            ); 0]
        );
    }
}
