//! Several named timers and daily alarms in one widget. They keep running on other
//! screens and after a restart, and ring until someone taps them.
pub use margo_ui_kit::timers::*;

use super::*;
use chrono::Timelike;

/// Milliseconds until a timer nobody stops becomes quiet.
pub const RING: i64 = 120_000;
const TOUCH: f32 = 72.;

pub fn stamp() -> i64 {
    Local::now().timestamp_millis()
}

fn write(s: &Deck, id: u64, all: &[Timer]) {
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

/// Ring and stop on time. Runs once a second on the controller.
pub fn tick(s: &mut Deck) {
    let now = stamp();
    let mut running = Vec::new();
    {
        let mut bells = s.bells.lock().unwrap();
        for id in widgets(s) {
            let mut all = read(s, id);
            let mut late = false;
            for t in &mut all {
                if let Some(at) = t.until
                    && (at + RING <= now || bells.done.contains(&at))
                {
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
            if t.until.is_some_and(|at| at + RING <= now) {
                t.stop(now)
            }
        }
        bells.done.retain(|at| at + RING > now)
    }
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
    let across = across.min(all.len().div_ceil(down)).max(1);
    let cell = (inner - gap * (across - 1) as f32) / across as f32;
    let fits = across * down;
    let shown = if all.len() > fits {
        fits - 1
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
        let side = 58. * u;
        let main = cell - small * (side + gap);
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
        let mut whole = row().gap(gap).child(face);
        if small > 0. {
            let square = |inside: El, name: &str| {
                el().size(side, line)
                    .center()
                    .radius(17. * u)
                    .fill(ink(0.29))
                    .child(inside)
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
    if shown < all.len() {
        cells.push(el().size(place[0], place[1]).center().child(label(
            t!("timers-more", count = all.len() - shown),
            18. * u,
            ink(0.8),
        )))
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
    col()
        .size(w, h)
        .center()
        .child(page.offset(back[0], back[1]))
}

/// Covers the display while a timer rings, whatever screen is open.
pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let names = calls(s);
    if names.is_empty() {
        return None;
    }
    let u = layout::unit(w, h).max(0.5);
    let count = names.len();
    let wide = (900. * u).min(w - 40. * u);
    let panel = col()
        .size(wide, 430. * u)
        .center()
        .gap(17. * u)
        .radius(54. * u)
        .fill(ink(0.18))
        .border(2. * u, ink(0.42))
        .child(
            label(names.join(", "), 62. * u, ink(1.))
                .max_w(wide - 80. * u)
                .truncate_fade(),
        )
        .child(label(
            if count > 1 {
                t!("timers-ready-many")
            } else {
                t!("timers-ready")
            },
            31. * u,
            ink(0.82),
        ))
        .child(
            el().size(420. * u, 122. * u)
                .center()
                .radius(36. * u)
                .fill(blue())
                .child(label(t!("common-stop"), 43. * u, themes::over(blue()))),
        );
    Some(
        el().key("timer-ringing")
            .absolute(0., 0.)
            .size(w, h)
            .center()
            .fill(ink(0.05).alpha(0.82))
            .role("button")
            .label(t!("timers-stop", names = names.join(", ")))
            .on_press(|s: &mut Deck, tx: &mut Tx| {
                stop_all(s);
                tx.animated()
            })
            .child(panel),
    )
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
                let mut all = read(s, id);
                all.push(Timer::new(t!("timers-timer"), 600));
                write(s, id, &all);
                select(s, id, all.len() - 1);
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
