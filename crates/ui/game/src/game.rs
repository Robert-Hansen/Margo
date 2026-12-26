//! Frames per second of the game in front, with temperatures and load. Windows and the X
//! server report every picture a program shows; counting those needs no change to the game
//! itself. macOS tells no other program, so there games are noticed but not counted.
pub use margo_ui_gauges::game::stop;
pub use margo_ui_gauges::game::*;

use super::*;
#[cfg(debug_assertions)]
use std::collections::VecDeque;

/// Count only while a widget needs it. Runs once a second on the controller.
pub fn watch(s: &Deck) {
    let on = s.layouts.iter().flatten().any(|r| r.kind == KIND) || s.scenes.wants_games();
    if cfg!(any(test, feature = "testing")) || shows::on() {
        return;
    }
    {
        let mut c = COUNTER.lock().unwrap();
        if c.history.is_none() {
            let saved = fs::read(FILE).ok();
            let saved = saved.and_then(|b| serde_json::from_slice(&b).ok());
            c.history = Some(saved.unwrap_or_default())
        }
        if c.on != on {
            c.on = on;
            c.denied = false;
            drop(c);
            if on {
                std::thread::spawn(system::count);
            } else {
                stop()
            }
            return;
        }
        if on {
            c.second(system::front(), system::alive, clock())
        }
    }
}

fn duration(seconds: u32) -> String {
    match seconds / 60 {
        m if m >= 60 => t!("common-hours-minutes", hours = m / 60, minutes = m % 60),
        m => t!("common-minutes-short", count = m),
    }
}

fn day(at: i64) -> String {
    use chrono::TimeZone;

    let Some(t) = Local.timestamp_opt(at, 0).earliest() else {
        return String::new();
    };
    match (Local::now().date_naive() - t.date_naive()).num_days() {
        ..=0 => t!("game-today", time = t.format("%H:%M").to_string()),
        1 => t!("dates-yesterday").into(),
        2..=6 => t.written("%A"),
        _ => t.written(t!("dates-day-month")),
    }
}

/// The line of a finished game, from the slowest to the fastest second.
fn curve(line: &[f32], w: f32, h: f32, c: Color) -> El {
    let top = line.iter().copied().fold(1., f32::max) * 1.05;
    let step = w / (line.len().max(2) - 1) as f32;
    let points: Vec<_> = line
        .iter()
        .enumerate()
        .map(|(i, v)| [i as f32 * step, h - v / top * h])
        .collect();
    let width = (h * 0.045).max(1.5);
    let shape = rune::Shape::new().stroke_with(points, false, width, rune::LineCap::Round, c);
    rune::canvas(shape).size(w, h)
}

fn past(s: &Deck, g: &Game, place: String, w: f32, h: f32) -> El {
    let u = (w / 320.).min(h / 232.);
    let inner = w - 28. * u;
    let number = |name: &str, value: f32| {
        row()
            .center_y()
            .gap(7. * u)
            .child(label(format!("{value:.0}"), 36. * u, ink(1.)))
            .child(label(name, 16. * u, ink(0.8)))
    };
    let space = h - 146. * u;
    col().size(w, h).center().child(
        col()
            .w(inner)
            .gap(5. * u)
            .child(
                row()
                    .w(inner)
                    .justify_between()
                    .child(
                        label(&g.name, 22. * u, ink(1.))
                            .max_w(inner - 60. * u)
                            .truncate_fade(),
                    )
                    .child(label(place, 17. * u, ink(0.7))),
            )
            .child(label(
                format!("{}  ·  {}", day(g.at), duration(g.seconds)),
                17. * u,
                tint(s),
            ))
            .child(
                row()
                    .gap(20. * u)
                    .child(number(t!("game-mean"), g.average))
                    .child(number(t!("game-low"), g.low)),
            )
            .child(curve(&g.line, inner, space.max(20. * u), charts::accent(s))),
    )
}

/// Show the next older game, and after the last one the present again.
fn older() {
    let mut c = COUNTER.lock().unwrap();
    let count = c.history.as_ref().map_or(0, Vec::len);
    let next = c.look.map_or(0, |l| l.0 + 1);
    c.look = (next < count).then(|| (next, Instant::now()))
}

pub fn draw(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    if preview {
        return present(s, w, h, true);
    }
    let c = COUNTER.lock().unwrap();
    let look = c.look.filter(|l| l.1.elapsed().as_secs() < 30);
    let now = c.game.as_ref().and_then(|g| c.pace(g.0, clock()));
    let all = c.history.as_deref().unwrap_or_default();
    let place = |i: usize| format!("{} / {}", i + 1, all.len());
    let old = look.and_then(|(i, _)| Some((all.get(i)?.clone(), place(i))));
    let last = all.first().filter(|_| now.is_none()).cloned();
    drop(c);
    let u = (w / 320.).min(h / 232.);
    let face = match (old, last) {
        (Some((g, place)), _) => past(s, &g, place, w, h),
        (None, Some(g)) => idle(s, &g, w, h),
        (None, None) => present(s, w, h, false),
    };
    gesture(face.key("game-stats"), u, |_| older())
}

/// Nothing runs: how the last game went, and how the computer does now.
fn idle(s: &Deck, g: &Game, w: f32, h: f32) -> El {
    let u = (w / 320.).min(h / 232.);
    let inner = w - 24. * u;
    let small = |t: String, c| label(t, 15.5 * u, c);
    let number = row()
        .center_y()
        .gap(12. * u)
        .child(label(format!("{:.0}", g.average), 50. * u, ink(1.)))
        .child(
            col()
                .gap(1. * u)
                .child(small(t!("game-average").into(), ink(1.)))
                .child(small(t!("game-lowest", low = decimal(g.low, 0)), ink(0.82))),
        );
    let top = col()
        .w(inner)
        .child(
            row()
                .w(inner)
                .justify_between()
                .child(small(t!("game-last").into(), tint(s)))
                .child(small(day(g.at), ink(0.82))),
        )
        .child(fitted(&g.name, 25. * u, inner, ink(1.)))
        .child(number);
    col()
        .size(w, h)
        .center()
        .gap(9. * u)
        .child(top)
        .child(tiles(s, processor(&s.data.hardware), inner, u))
}

fn present(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    let (name, pace, denied) = if preview {
        let pace = Pace {
            fps: 144.,
            low: 118.,
        };
        (t!("game-game").into(), Some(pace), false)
    } else {
        let c = COUNTER.lock().unwrap();
        let game = c.game.clone();
        let pace = game.as_ref().and_then(|g| c.pace(g.0, clock()));
        (game.map_or_default(|g| g.1), pace, c.denied)
    };
    let u = (w / 320.).min(h / 232.);
    let inner = w - 24. * u;
    let mut top = col().size(inner, 122. * u).center();
    if let Some(p) = &pace {
        top = top
            .child(
                row()
                    .gap(9. * u)
                    .center_y()
                    .child(label(format!("{:.0}", p.fps), 74. * u, ink(1.)))
                    .child(label(t!("game-fps"), 25. * u, tint(s))),
            )
            .child(fitted(
                &t!("game-low-of", name = name, low = decimal(p.low, 0)),
                18. * u,
                inner,
                ink(0.82),
            ))
    } else {
        let idle = (language::text(NO_GAME.0), language::text(NO_GAME.1));
        let (title, text) = if denied && !COUNTS && !name.is_empty() {
            (name.as_str(), idle.1)
        } else if denied && !COUNTS {
            idle
        } else if denied && !cfg!(windows) {
            (t!("game-no-fps"), t!("game-no-fps-help"))
        } else if denied {
            (t!("game-no-permission"), t!("game-no-permission-help"))
        } else {
            idle
        };
        top = top
            .gap(6. * u)
            .child(label(title, 25. * u, ink(1.)))
            .child(label(text, 18. * u, ink(0.8)))
    }
    let heat = if preview {
        Some(62.)
    } else {
        processor(&s.data.hardware)
    };
    let line = tiles(s, heat, inner, u);
    col().size(w, h).center().gap(6. * u).child(top).child(line)
}

/// Temperature and load of both processors.
fn tiles(s: &Deck, heat: Option<f32>, inner: f32, u: f32) -> El {
    let value = |v: Option<f32>, unit: &str| match v {
        Some(v) => format!("{v:.0}{unit}"),
        None => "—".into(),
    };
    let tiles = [
        (t!("game-cpu-heat"), value(heat, "°")),
        (t!("game-cpu-load"), value(dashboard::reading(s, 3), "%")),
        (t!("game-gpu-heat"), value(s.data.gpu[0], "°")),
        (t!("game-gpu-load"), value(dashboard::reading(s, 1), "%")),
    ];
    let gap = 7. * u;
    let cell = (inner - 3. * gap) / 4.;
    let mut line = row().gap(gap);
    for (name, value) in tiles {
        line = line.child(
            col()
                .size(cell, 82. * u)
                .center()
                .gap(3. * u)
                .radius(14. * u)
                .fill(ink(0.27))
                .child(label(value, 26. * u, ink(1.)))
                .child(fitted(name, 14. * u, cell - 8. * u, ink(0.82))),
        )
    }
    line
}

fn sample(i: i64) -> Game {
    let wave = |n: usize| 118. + 22. * (n as f32 / 5.).sin() + 9. * (n as f32 * 1.7).sin();
    Game {
        name: ["Space Racer", "Dungeon"][i as usize % 2].into(),
        at: Local::now().timestamp() - i * 90_000 - 600,
        seconds: 4500,
        average: 118.,
        low: 74.,
        line: (0..POINTS).map(wave).collect(),
    }
}

/// A made up game that runs, for films.
#[cfg(debug_assertions)]
pub fn show(now: f32) {
    let mut c = COUNTER.lock().unwrap();
    let end = clock();
    let mut at = end - 2 * SECOND;
    let mut list = VecDeque::new();
    while at < end {
        list.push_back(at);
        let t = now + (at - end) as f32 / SECOND as f32;
        let fps = 141. + 11. * (t / 2.3).sin() + 6. * (t * 1.3).sin();
        at += (SECOND as f32 / fps) as i64;
    }
    c.shown = Some([(1, list)].into());
    c.game = Some((1, "Space Racer".into()));
    c.history = Some(vec![sample(0), sample(1)])
}

pub fn history_scene(s: &mut Deck) {
    COUNTER.lock().unwrap().history = Some(vec![sample(0), sample(1)]);
    timers::scene(s);
}

pub fn settings(s: &Deck, k: &Kit) -> Vec<El> {
    let (denied, count) = {
        let c = COUNTER.lock().unwrap();
        (c.denied, c.history.as_ref().map_or(0, Vec::len))
    };
    let heat = processor(&s.data.hardware);
    vec![
        setting(
            t!("game-fps"),
            if !COUNTS {
                t!("game-help-mac")
            } else if denied && !cfg!(windows) {
                t!("game-help-no-x11")
            } else if denied {
                t!("game-help-permission")
            } else if cfg!(windows) {
                t!("game-help-windows")
            } else {
                t!("game-help-x11")
            },
            body(if !COUNTS || denied && !cfg!(windows) {
                t!("game-not-possible")
            } else if denied {
                t!("game-not-allowed")
            } else {
                t!("common-ready")
            }),
        ),
        setting(
            t!("game-cpu-temperature"),
            if heat.is_some() {
                if cfg!(windows) {
                    t!("game-heat-from-monitor")
                } else {
                    t!("game-heat-from-sensors")
                }
            } else if !cfg!(windows) {
                t!("game-heat-none")
            } else {
                t!("game-heat-help")
            },
            body(if heat.is_some() {
                t!("common-ready")
            } else {
                t!("common-not-found")
            }),
        ),
        setting(
            t!("game-history"),
            &match count {
                0 => t!("game-history-empty").into(),
                n => t!("game-history-count", count = n),
            },
            if count == 0 {
                controls::constrained(
                    controls::button(t!("game-clear")),
                    k,
                    true,
                    t!("game-nothing-to-clear"),
                )
            } else {
                controls::hold(k, t!("common-hold-to-clear"), "games-clear", |_| {
                    let mut c = COUNTER.lock().unwrap();
                    c.history = Some(Vec::new());
                    c.look = None;
                    if !voice::preview() {
                        let _ = fs::write(FILE, "[]");
                    }
                })
            },
        ),
    ]
}
