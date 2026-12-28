//! Several named timers and daily alarms in one widget. They keep running on other
//! screens and after a restart, and ring until someone taps them, or for two minutes.
pub use margo_ui_kit::timers::*;

use super::*;
use chrono::Timelike;
use needs::Need;
use std::time::Instant;

/// Milliseconds until a timer nobody stops becomes quiet.
pub const RING: i64 = 120_000;
/// How many missed timers a message names.
const NAMED: usize = 3;
const TOUCH: f32 = 72.;

pub fn stamp() -> i64 {
    Local::now().timestamp_millis()
}

/// When a timer was due, with the day if that was not today.
fn clock(at: i64) -> String {
    let at = moment(at);
    if at.date_naive() == Local::now().date_naive() {
        at.format("%H:%M").to_string()
    } else {
        at.written(&format!("{} %H:%M", t!("dates-short")))
    }
}

pub fn write(s: &Deck, id: u64, all: &[Timer]) {
    s.work.set(id, serde_json::to_string(all).unwrap(), 0);
    s.work.save();
}

pub fn change(s: &mut Deck, id: u64, i: usize, edit: impl Fn(&mut Timer)) {
    let mut all = read(s, id);
    if let Some(t) = all.get_mut(i) {
        edit(t);
        write(s, id, &all);
        sound(ringing(s))
    }
}

/// The focus and rest timers, which only count down once.
fn short(s: &Deck) -> Vec<(u64, &'static str)> {
    let all = s.layouts.iter().flatten();
    all.filter_map(|r| match r.kind {
        kinds::FOCUS => Some((r.id, t!("widgets-focus"))),
        kinds::REST => Some((r.id, t!("widgets-rest"))),
        _ => None,
    })
    .collect()
}

/// Ends the short ones that are due since `ago` milliseconds, and says which.
fn end(s: &mut Deck, now: i64, ago: i64) -> Vec<(i64, String)> {
    let mut ended = Vec::new();
    {
        let mut all = s.sessions.0.lock().unwrap();
        for (id, name) in short(s) {
            if let Some(v) = all.get_mut(&id)
                && let Some(at) = v.until.take_if(|at| *at + ago <= now)
            {
                ended.push((at, name.to_owned()))
            }
        }
    }
    if !ended.is_empty() {
        instruments::remember(s)
    }
    ended
}

pub fn widgets(s: &Deck) -> impl Iterator<Item = u64> {
    s.layouts
        .iter()
        .flatten()
        .filter(|r| r.kind == KIND)
        .map(|r| r.id)
}

/// Find the timers of the profiles that are not open. Runs once, at the start.
pub fn wake(s: &Deck) {
    if !profiles::stored() {
        return;
    }
    for id in s.profiles.ids().filter(|id| *id != s.profile) {
        let Some(layouts) = fs::read(profiles::file(id, "layout.bin"))
            .ok()
            .and_then(|b| layout::decode(b.get(29..)?))
        else {
            continue;
        };
        let work = work::Work::load(id, &layouts);
        let all = layouts.iter().flatten().filter(|r| r.kind == KIND);
        let running: Vec<Timer> = all
            .filter_map(|r| serde_json::from_str::<Vec<Timer>>(&work.config(r.id)?.0).ok())
            .flatten()
            .filter(|t| t.until.is_some())
            .collect();
        s.bells.lock().unwrap().away.insert(id, running);
    }
}

pub fn calls(s: &Deck) -> Vec<String> {
    let now = stamp();
    let mut names: Vec<_> = widgets(s)
        .flat_map(|id| read(s, id))
        .filter(|t| t.rings(now))
        .map(|t| t.name)
        .collect();
    {
        let all = s.sessions.0.lock().unwrap();
        let due = |id| {
            all.get(&id)
                .and_then(|v| v.until)
                .is_some_and(|at| at <= now)
        };
        let short = short(s).into_iter().filter(|(id, _)| due(*id));
        names.extend(short.map(|(_, name)| name.to_owned()))
    }
    let bells = s.bells.lock().unwrap();
    let away = bells.away.iter().filter(|b| *b.0 != s.profile);
    names.extend(
        away.flat_map(|b| b.1)
            .filter(|t| t.rings(now))
            .map(|t| t.name.clone()),
    );
    names
}

pub fn ringing(s: &Deck) -> bool {
    !calls(s).is_empty()
}

/// Tell which timers were due while the computer slept or Margo was closed.
fn tell(s: &mut Deck, missed: &[(i64, String)]) {
    if missed.is_empty() {
        return;
    }
    let one = |(at, name): &(i64, String)| t!("timers-missed-at", name = name, time = clock(*at));
    let names: Vec<_> = missed.iter().take(NAMED).map(one).collect();
    let names = names.join(" · ");
    let text = match missed.len().saturating_sub(NAMED) {
        0 => t!("timers-missed", names = names),
        count => t!("timers-missed-many", names = names, count = count),
    };
    // Not through `status`, which holds one message, and waking up may bring others.
    s.notices.push(notices::check(text), Instant::now());
    // Nobody may be there yet, so it stays until somebody closes it.
    if let Some(notice) = s.notices.all.last_mut() {
        notice.until = None
    }
}

/// Ring and stop on time. Runs once a second on the controller.
pub fn tick(s: &mut Deck) {
    let now = stamp();
    let mut running = Vec::new();
    let mut missed = Vec::new();
    let last;
    {
        let mut bells = s.bells.lock().unwrap();
        last = std::mem::replace(&mut bells.last, now);
        for id in widgets(s) {
            let mut all = read(s, id);
            let mut late = false;
            for t in &mut all {
                if let Some(at) = t.until
                    && (at + RING <= now || bells.done.contains(&at))
                {
                    if at > last && !bells.done.contains(&at) {
                        missed.push((at, t.name.clone()))
                    }
                    t.stop(now);
                    late = true
                }
            }
            if late {
                write(s, id, &all)
            }
            running.extend(all.into_iter().filter(|t| t.until.is_some()))
        }
        bells.away.insert(s.profile, running);
        bells
            .away
            .retain(|id, _| *id == s.profile || s.profiles.has(*id));
        for t in bells.away.values_mut().flatten() {
            if let Some(at) = t.until.filter(|at| at + RING <= now) {
                // The first look finds what the files say, which may have rung long ago.
                if last > 0 && at > last {
                    missed.push((at, t.name.clone()))
                }
                t.stop(now)
            }
        }
        bells.done.retain(|at| at + RING > now)
    }
    let ended = end(s, now, RING);
    missed.extend(ended.into_iter().filter(|(at, _)| *at > last));
    missed.sort_by_key(|m| m.0);
    tell(s, &missed);
    sound(ringing(s))
}

pub fn stop_all(s: &mut Deck) {
    let now = stamp();
    for id in widgets(s) {
        let mut all = read(s, id);
        for t in all.iter_mut().filter(|t| t.rings(now)) {
            t.stop(now)
        }
        write(s, id, &all)
    }
    end(s, now, 0);
    let mut bells = s.bells.lock().unwrap();
    let Bells { away, done, .. } = &mut *bells;
    for t in away.values_mut().flatten().filter(|t| t.rings(now)) {
        done.extend(t.until);
        t.stop(now)
    }
    drop(bells);
    sound(false)
}

/// Start or end the sound, if that is a change.
fn sound(on: bool) {
    use std::sync::atomic::{AtomicBool, Ordering};

    static ON: AtomicBool = AtomicBool::new(false);
    if cfg!(any(test, feature = "testing")) || ON.swap(on, Ordering::Relaxed) == on {
        return;
    }
    #[cfg(not(windows))]
    crate::unix::ring(on);
    // SAFETY: The name of the file ends in zero. Windows has read it when the call returns.
    #[cfg(windows)]
    unsafe {
        use windows::{Win32::Media::Audio::*, core::*};

        if !on {
            let _ = PlaySoundW(PCWSTR::null(), None, SND_ASYNC);
            return;
        }
        let folder = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let file = HSTRING::from(format!(r"{folder}\Media\Alarm01.wav"));
        let again = SND_ASYNC | SND_LOOP;
        if !PlaySoundW(&file, None, again | SND_FILENAME | SND_NODEFAULT).as_bool() {
            let _ = PlaySoundW(w!("SystemExclamation"), None, again | SND_ALIAS);
        }
    }
}

pub fn draw(s: &Deck, id: u64, w: f32, h: f32, preview: bool) -> El {
    let now = stamp();
    let all = read(s, id);
    let u = (w / 318.).min(h / 238.).min(1.4);
    let gap = 7. * u;
    let (inner, tall) = (w - 16. * u, h - 8. * u);
    let line = TOUCH * u;
    let down = (((tall + gap) / (line + gap)) + 0.01).floor().max(1.) as usize;
    let across = ((inner + gap) / (290. * u + gap)).floor().clamp(1., 4.) as usize;
    // One more place adds a timer.
    let more = !preview && all.len() < LIMIT;
    let count = all.len() + usize::from(more);
    let across = across.min(count.div_ceil(down)).max(1);
    let cell = (inner - gap * (across - 1) as f32) / across as f32;
    let shown = if preview {
        all.len().min(across * down)
    } else {
        all.len()
    };
    // Each one holds the space to the next, so both go when it folds away.
    let (fold, place, back) = if across == 1 {
        (flair::Fold::Up, [cell, line + gap], [0., gap / 2.])
    } else {
        (flair::Fold::Left, [cell + gap, line], [gap / 2., 0.])
    };
    let mut cells: Vec<El> = Vec::new();
    for (i, t) in all[..shown].iter().enumerate() {
        let rings = t.rings(now);
        let small = if t.active() && !rings { 2. } else { 0. };
        // The touch reaches over the gaps around the smaller buttons.
        let side = 58. * u;
        let main = cell - small * line;
        let glyph = match (t.alarm, t.until) {
            _ if rings => "close",
            (true, Some(_)) => "speaker",
            (true, None) => "silent",
            (_, Some(_)) => "pause",
            _ => "play",
        };
        let on = t.until.is_some();
        let fill = if rings {
            oklcha(0.52, 0.19, 25., 1.)
        } else if on {
            charts::accent(s).alpha(0.3)
        } else {
            ink(0.29)
        };
        let caption = match (rings, t.alarm, on) {
            (true, ..) => t!("timers-tap-to-stop", name = t.name),
            (_, true, true) => t!("timers-is-on", name = t.name),
            (_, true, false) => t!("timers-is-off", name = t.name),
            _ => t.name.clone(),
        };
        let face = row()
            .size(main, line)
            .center_y()
            .gap(13. * u)
            .px(15. * u)
            .radius(17. * u)
            .fill(fill)
            .child(icons::symbol(glyph, 29. * u, ink(1.)))
            .child(
                col()
                    .child(flair::roll(
                        &format!("timer-time-{id}-{i}"),
                        t.time(now),
                        studio::font(29. * u, 600.),
                        studio::foreground(ink(1.)),
                        preview,
                    ))
                    .child(
                        label(&caption, 17. * u, ink(0.86))
                            .max_w(main - 74. * u)
                            .truncate_fade(),
                    ),
            )
            .label(format!("{caption}, {}", t.time(now)));
        let mut whole = row().child(face);
        if small > 0. {
            let square = |inside: El, name: &str| {
                let face = el()
                    .size(side, line)
                    .center()
                    .radius(17. * u)
                    .fill(ink(0.29))
                    .child(inside);
                el().size(line, line)
                    .center()
                    .radius(17. * u)
                    .press_brightness(1.3)
                    .child(face)
                    .label(format!("{name} {}", t.name))
                    .role("button")
                    .cursor(rune::Cursor::Pointer)
                    .press(ink(0.55).alpha(0.28))
                    .feedback()
            };
            whole = whole
                .child(
                    square(label("+1", 23. * u, ink(1.)), t!("timers-one-more"))
                        .on_press(move |s: &mut Deck| change(s, id, i, Timer::extend))
                        .key(format!("timer-more-{id}-{i}")),
                )
                .child(
                    square(
                        icons::symbol("replay", 28. * u, ink(1.)),
                        t!("common-reset"),
                    )
                    .on_press(move |s: &mut Deck| change(s, id, i, Timer::reset))
                    .key(format!("timer-reset-{id}-{i}")),
                )
        }
        if preview {
            cells.push(el().size(place[0], place[1]).child(whole));
            continue;
        }
        let swipe = flair::Swipe {
            key: format!("timer-{id}-{i}"),
            size: [cell, line],
            radius: 17. * u,
            u,
            fold,
            gap,
            screens: true,
        };
        let press = move |s: &mut Deck| change(s, id, i, |t| t.press(stamp()));
        cells.push(swipe.row(whole, Some(Box::new(press)), &t.name, move |s| {
            let mut all = read(s, id);
            if i < all.len() {
                all.remove(i);
                write(s, id, &all);
                sound(ringing(s))
            }
        }))
    }
    if more {
        let face = row()
            .size(cell, line)
            .center()
            .gap(10. * u)
            .radius(17. * u)
            .fill(ink(0.2))
            .child(icons::symbol("plus", 26. * u, ink(0.9)))
            .child(label(t!("timers-new"), 20. * u, ink(0.9)))
            .label(t!("timers-new"));
        let face = gesture(face, u, move |s| add(s, id)).key(format!("timer-new-{id}"));
        cells.push(el().size(place[0], place[1]).child(face))
    }
    let mut page = col().gap(if across == 1 { 0. } else { gap });
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        let mut r = row();
        for cell in cells.by_ref().take(across) {
            r = r.child(cell)
        }
        page = page.child(r)
    }
    let whole = col().size(w, h).center();
    if all.is_empty() {
        return whole
            .gap(14. * u)
            .child(label(t!("timers-empty"), 22. * u, ink(0.9)).key("timers-empty"))
            .child(page.key("timers-page"));
    }
    if preview || count.div_ceil(across) <= down {
        return whole.child(page.offset(back[0], back[1]));
    }
    whole.child(
        col()
            .size(inner, tall)
            .key(format!("timers-list-{id}"))
            .scroll(rune::ScrollSpec::default())
            .scroll_edge_fade(30. * u)
            .child(page),
    )
}

fn add(s: &mut Deck, id: u64) {
    let mut all = read(s, id);
    if all.len() < LIMIT {
        all.push(Timer::new(t!("timers-timer"), 600));
        write(s, id, &all)
    }
}

/// What the card says while a timer rings, whatever screen is open.
pub fn need(s: &Deck) -> Option<Need> {
    let names = calls(s);
    let about = match names.len() {
        0 => return None,
        1 => t!("timers-ready"),
        _ => t!("timers-ready-many"),
    };
    let names = names.join(", ");
    let mut need = Need::new(format!("timer-{names}"), "time", [names, about.into()]);
    need.loud = true;
    Some(need.main("timer-stop", t!("common-stop"), stop_all))
}

fn edit(s: &mut Deck, id: u64, act: impl Fn(&mut Timer)) {
    let i = s.timer;
    change(s, id, i, |t| {
        t.reset();
        act(t)
    });
    save(s)
}

fn rename(s: &mut Deck, id: u64) {
    let name = s.work_input.text.trim().to_owned();
    if name.is_empty() || name.chars().count() > 24 {
        s.status = notices::check(t!("timers-name-length"));
        return;
    }
    let i = s.timer;
    change(s, id, i, |t| t.name = name.clone());
    save(s)
}

pub fn settings(s: &Deck, id: u64, w: f32, k: &Kit) -> El {
    let all = read(s, id);
    let i = s.timer.min(all.len().saturating_sub(1));
    let press = |name: String, key: String, act: Box<dyn Fn(&mut Deck)>| {
        controls::button(name)
            .on_press(move |s: &mut Deck| act(s))
            .build(k)
            .key(key)
            .clickable()
    };
    let mut picks = row().w(w).gap(7.).center_y().flex_wrap();
    for (j, t) in all.iter().enumerate() {
        let name = if j == i {
            format!("• {}", t.name)
        } else {
            t.name.clone()
        };
        picks = picks.child(press(
            name,
            format!("timer-pick-{j}"),
            Box::new(move |s| select(s, id, j)),
        ))
    }
    let mut rows = vec![picks.py(8.)];
    if let Some(t) = all.get(i) {
        let input = controls::field(t!("common-name"), &s.work_input)
            .on_edit(|s: &mut Deck| &mut s.work_input)
            .on_submit(move |s: &mut Deck, _| rename(s, id))
            .build(k)
            .key("timer-name");
        rows.push(setting(
            t!("common-name"),
            "",
            row()
                .center_y()
                .gap(8.)
                .child(el().w(controls::FIELD).child(input))
                .child(press(
                    t!("common-apply").into(),
                    "timer-apply".into(),
                    Box::new(move |s| rename(s, id)),
                )),
        ));
        rows.push(setting(
            t!("common-type"),
            "",
            controls::choice_action(
                k,
                "timer-type",
                &[t!("timers-timer"), t!("timers-alarm")],
                t.alarm as usize,
                move |s, n| {
                    edit(s, id, |t| {
                        if t.alarm != (n == 1) {
                            t.alarm = n == 1;
                            t.seconds = if t.alarm { 7 * 3600 } else { 600 }
                        }
                    })
                },
            ),
        ));
        let (steps, text): ([(&str, i32); 4], _) = if t.alarm {
            (
                [
                    (t!("timers-less-hour"), -3600),
                    (t!("timers-less-minutes"), -300),
                    (t!("timers-more-minutes"), 300),
                    (t!("timers-more-hour"), 3600),
                ],
                t.time(0),
            )
        } else {
            let minutes = t.seconds / 60;
            (
                [("−10", -600), ("−1", -60), ("+1", 60), ("+10", 600)],
                if minutes >= 60 {
                    t!(
                        "common-hours-minutes",
                        hours = minutes / 60,
                        minutes = minutes % 60
                    )
                } else {
                    t!("common-minutes-short", count = minutes)
                },
            )
        };
        let mut line = row().center_y().gap(7.);
        for (n, (name, step)) in steps.into_iter().enumerate() {
            if n == 2 {
                line = line.child(el().w(92.).center().child(body(text.clone())))
            }
            line = line.child(press(
                name.into(),
                format!("timer-step-{n}"),
                Box::new(move |s| {
                    edit(s, id, |t| {
                        let next = t.seconds as i32 + step;
                        t.seconds = if t.alarm {
                            next.rem_euclid(86_400)
                        } else {
                            next.clamp(60, 86_400)
                        } as u32
                    })
                }),
            ))
        }
        rows.push(setting(
            if t.alarm {
                t!("timers-time")
            } else {
                t!("timers-length")
            },
            if t.alarm { t!("timers-alarm-help") } else { "" },
            line,
        ))
    }
    let mut last = row().center_y().gap(8.);
    if !all.is_empty() {
        last = last.child(press(
            t!("common-remove").into(),
            "timer-remove".into(),
            Box::new(move |s| {
                let mut all = read(s, id);
                let i = s.timer.min(all.len().saturating_sub(1));
                if i < all.len() {
                    all.remove(i);
                    write(s, id, &all);
                    select(s, id, i.saturating_sub(1));
                    save(s)
                }
            }),
        ))
    }
    if all.len() < LIMIT {
        last = last.child(press(
            t!("common-add").into(),
            "timer-add".into(),
            Box::new(move |s| {
                add(s, id);
                select(s, id, read(s, id).len() - 1);
                save(s)
            }),
        ))
    }
    rows.push(setting(
        &t!("timers-count", count = all.len(), LIMIT = LIMIT),
        "",
        last,
    ));
    group(w, rows).key("settings")
}

pub fn scene(s: &mut Deck) {
    layout::daily_layout(s);
    let now = stamp();
    let id = widgets(s).next().unwrap();
    let mut all = read(s, id);
    all[0].until = Some(now + 83_000);
    all[1].left = Some(400_000);
    all.push(Timer {
        name: "Wake up".into(),
        alarm: true,
        seconds: Local::now().hour() * 3600,
        until: Some(now + 9_000_000),
        ..Default::default()
    });
    write(s, id, &all)
}

/// Timers that run while a film goes on.
#[cfg(debug_assertions)]
pub fn show(s: &mut Deck, id: u64, gone: f32) {
    let mut all = read(s, id);
    all[0].until = Some(stamp() + 83_000 - (gone * 1000.) as i64);
    all[1].left = Some(400_000);
    s.work.set(id, serde_json::to_string(&all).unwrap(), 0)
}

pub fn ringing_scene(s: &mut Deck) {
    scene(s);
    let id = widgets(s).next().unwrap();
    let mut all = read(s, id);
    all[0].until = Some(stamp() - 1000);
    write(s, id, &all)
}

pub fn settings_scene(s: &mut Deck) {
    scene(s);
    s.panel = 2;
    let i = s.layouts[0].iter().position(|r| r.kind == KIND).unwrap();
    layout::select(s, i);
    let id = s.layouts[0][i].id;
    select(s, id, 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// What Margo tells when it looks at the clock now, and last did so `ago` milliseconds
    /// before.
    fn told(s: &mut Deck, ago: i64) -> Vec<String> {
        s.bells.lock().unwrap().last = stamp() - ago;
        s.notices.all.clear();
        tick(s);
        s.notices.all.iter().map(|n| n.msg.clone()).collect()
    }

    /// A deck where so many timers were due 20 minutes ago.
    fn overdue(count: usize) -> (Deck, u64, i64) {
        let mut s = init();
        scene(&mut s);
        let id = widgets(&s).next().unwrap();
        let at = stamp() - 1_200_000;
        let late = |name: &&str| Timer {
            until: Some(at),
            ..Timer::new(name, 180)
        };
        let names = ["Tea", "Food", "Break", "Walk", "Bread"];
        let all: Vec<_> = names[..count].iter().map(late).collect();
        write(&s, id, &all);
        (s, id, at)
    }

    #[test]
    fn a_timer_that_was_due_during_sleep_is_told_once() {
        let (mut s, id, at) = overdue(1);
        let expected = format!("Missed: Tea, {}", clock(at));
        assert_eq!(told(&mut s, 1_800_000), [expected]);
        // Nobody may be there when the computer wakes up, so the message stays.
        assert!(s.notices.all[0].until.is_none());
        assert!(!ringing(&s) && read(&s, id)[0].until.is_none());
        assert!(told(&mut s, 1000).is_empty());
    }

    #[test]
    fn many_missed_timers_are_one_message() {
        let (mut s, _, at) = overdue(5);
        let at = clock(at);
        let expected = format!("Missed: Tea, {at} · Food, {at} · Break, {at} and 2 more");
        assert_eq!(told(&mut s, 1_800_000), [expected]);
    }

    #[test]
    fn a_timer_that_rang_or_was_stopped_is_not_missed() {
        let (mut s, id, _) = overdue(1);
        assert!(told(&mut s, 1000).is_empty());
        assert!(read(&s, id)[0].until.is_none());
        let (mut s, id, at) = overdue(1);
        s.bells.lock().unwrap().done.insert(at);
        assert!(told(&mut s, 1_800_000).is_empty());
        assert!(read(&s, id)[0].until.is_none());
    }

    #[test]
    fn a_missed_timer_of_another_profile_is_told_unless_its_file_is_old() {
        let (mut s, _, at) = overdue(0);
        let id = s.profile + 1;
        s.profiles.book.profiles.push(profiles::Profile {
            id,
            name: "Work".into(),
            key: (0, 0),
        });
        let away = |s: &Deck| {
            let late = Timer {
                until: Some(at),
                ..Timer::new("Tea", 180)
            };
            s.bells.lock().unwrap().away.insert(id, vec![late]);
        };
        away(&s);
        assert_eq!(told(&mut s, 1_800_000).len(), 1);
        // Its file is only written while it is open. Right after a start, it may well have rung.
        away(&s);
        s.bells.lock().unwrap().last = 0;
        s.notices.all.clear();
        tick(&mut s);
        assert!(s.notices.all.is_empty());
    }

    #[test]
    fn focus_and_rest_ring_until_somebody_stops_them() {
        let mut s = init();
        s.layouts[0] = [kinds::FOCUS, kinds::FOCUS, kinds::REST]
            .map(|kind| layout::sized(kind, 8, 6))
            .into();
        let ids: Vec<_> = s.layouts[0].iter().map(|r| r.id).collect();
        let until = |s: &Deck, i: usize| s.sessions.0.lock().unwrap()[&ids[i]].until;
        let set = |s: &Deck, i: usize, at| {
            let mut all = s.sessions.0.lock().unwrap();
            all.entry(ids[i]).or_default().until = Some(at)
        };
        let later = stamp() + 60_000;
        for (i, at) in [stamp() - 10, later, stamp() - 10].into_iter().enumerate() {
            set(&s, i, at)
        }
        assert_eq!(calls(&s).len(), 2);
        assert!(told(&mut s, 1000).is_empty() && ringing(&s));
        stop_all(&mut s);
        assert!(!ringing(&s));
        assert_eq!([0, 1, 2].map(|i| until(&s, i)), [None, Some(later), None]);
        // One that was due while the computer slept is told instead.
        set(&s, 0, stamp() - 1_200_000);
        assert_eq!(told(&mut s, 1_800_000).len(), 1);
        assert_eq!(until(&s, 0), None);
    }

    #[test]
    fn the_day_is_told_unless_it_is_today() {
        let at = moment(1_780_000_000_000);
        let expected = at.format("%a %-d %b %H:%M").to_string();
        assert_eq!(clock(at.timestamp_millis()), expected);
        assert_eq!(clock(stamp()).len(), 5);
    }

    #[test]
    fn timers_ring_in_another_profile() {
        let mut s = init();
        scene(&mut s);
        let id = widgets(&s).next().unwrap();
        change(&mut s, id, 0, |t| t.until = Some(stamp() + 40));
        tick(&mut s);
        let (work, layouts) = (s.work.clone(), s.layouts.clone());
        let home = s.profile;
        assert!(s.profiles.has(home));
        // Another profile without any timers opens.
        s.profile = home + 1;
        s.work = Default::default();
        s.layouts.iter_mut().for_each(Vec::clear);
        tick(&mut s);
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(calls(&s), ["Tea"]);
        stop_all(&mut s);
        assert!(!ringing(&s));
        // It stays stopped when its own profile returns.
        (s.profile, s.work, s.layouts) = (home, work, layouts);
        tick(&mut s);
        assert!(!ringing(&s) && read(&s, id)[0].until.is_none());
    }
}
