pub use margo_ui_gauges::playback::*;

use super::*;
use std::path::PathBuf;

fn stamp(t: f64) -> String {
    let t = t.max(0.) as u64;
    format!("{}:{:02}", t / 60, t % 60)
}

fn timeline(s: &Deck, v: &Clip, w: f32, h: f32) -> El {
    let id = v.id;
    let total = v.duration();
    let (a, b) = v.snapshot().range(total);
    let at = |time: f64| {
        if total > 0. {
            (time / total).clamp(0., 1.) as f32 * w
        } else {
            0.
        }
    };
    let x = at(v.player.time());
    let bar = h * 0.11;
    let knob = h * 0.3;
    let line = |start: f32, end: f32, color: Color| {
        el().absolute(start, (h - bar) / 2.)
            .size((end - start).max(0.), bar)
            .radius(bar / 2.)
            .fill(color)
    };
    el().size(w, h)
        .key(format!("video-seek-{id}"))
        .cursor(rune::Cursor::ResizeEw)
        .hover(ink(0.5).alpha(0.12))
        .press(tint(s).alpha(0.16))
        .feedback()
        .child(line(0., w, ink(0.36)))
        .child(line(at(a), at(b), tint(s).alpha(0.4)))
        .child(line(at(a), x.min(at(b)), tint(s)))
        .child(
            el().absolute((x - knob / 2.).clamp(0., w - knob), (h - knob) / 2.)
                .size(knob, knob)
                .radius(knob / 2.)
                .fill(ink(1.)),
        )
        .on_drag(move |s: &mut Deck, d, tx| {
            tx.instant();
            if !d.cancelled
                && !d.escaped
                && let Some(v) = s.tools.clip(id)
            {
                v.seek(d.x / w, !matches!(d.phase, rune::Phase::Up))
            }
        })
        .touch_drag_axis(true)
}

fn caption(v: &Clip) -> &'static str {
    if v.snapshot().ended {
        t!("media-replay")
    } else if v.player.is_playing() {
        t!("common-pause")
    } else {
        t!("common-play")
    }
}

pub fn overlay_controls(s: &Deck, v: &Clip, base: El, w: f32, h: f32, u: f32) -> El {
    let id = v.id;
    let unit = (w / 490.).min(h / 280.);
    let state = v.snapshot();
    let show = state.controls == 0
        || state.controls == 1
            && (state.ended
                || state
                    .revealed
                    .is_some_and(|t| !v.player.is_playing() || t.elapsed().as_secs_f32() < 3.));
    if !show {
        return base.child(gesture(
            el().label(if state.controls == 1 {
                t!("media-show-controls")
            } else {
                caption(v)
            })
            .absolute(0., 0.)
            .size(w, h)
            .fill(ink(0.1).alpha(0.001)),
            u,
            move |s| {
                if let Some(v) = s.tools.clip(id) {
                    if state.controls == 1 {
                        v.state.lock().unwrap().revealed = Some(Instant::now())
                    } else {
                        v.toggle()
                    }
                }
            },
        ));
    }
    let icon = if state.ended {
        "replay"
    } else if v.player.is_playing() {
        "pause"
    } else {
        "triangle"
    };
    let play = gesture(
        el().label(caption(v))
            .size(68. * unit, 68. * unit)
            .radius(34. * unit)
            .center()
            .child(
                el().size(48. * unit, 48. * unit)
                    .radius(24. * unit)
                    .center()
                    .fill(ink(0.99))
                    .child(icons::symbol(icon, 25. * unit, ink(0.16))),
            ),
        u,
        move |s| {
            if let Some(v) = s.tools.clip(id) {
                v.toggle()
            }
        },
    );
    let time = |t: f64| {
        text(stamp(t))
            .font(studio::font(16. * unit, 560.))
            .color(ink(0.97))
    };
    let controls = row()
        .absolute(15. * unit, h - 82. * unit)
        .size(w - 30. * unit, 68. * unit)
        .radius(34. * unit)
        .border(unit, ink(1.).alpha(0.16))
        .center()
        .gap(13. * unit)
        .fill(ink(0.16).alpha(0.9))
        .child(play)
        .child(time(v.player.time()))
        .child(timeline(s, v, w - 280. * unit, 68. * unit))
        .child(time(v.player.duration().unwrap_or_default()));
    base.child(gesture(
        el().label(caption(v))
            .absolute(0., 0.)
            .size(w, h - 83. * unit)
            .fill(ink(0.1).alpha(0.001)),
        u,
        move |s| {
            if let Some(v) = s.tools.clip(id) {
                v.toggle()
            }
        },
    ))
    .child(controls)
}

pub fn settings(s: &Deck, k: &Kit, v: &Clip, w: f32) -> Vec<El> {
    let id = v.id;
    let state = v.snapshot();
    let (a, b) = state.range(v.duration());
    let icon = if state.ended {
        "replay"
    } else if v.player.is_playing() {
        "pause"
    } else {
        "triangle"
    };
    let play = el()
        .size(32., 32.)
        .center()
        .radius(16.)
        .role("button")
        .label(caption(v))
        .cursor(rune::Cursor::Pointer)
        .focusable(true)
        .fill(ink(1.))
        .hover(tint(s))
        .press(ink(0.45))
        .feedback()
        .child(icons::symbol(icon, 17., ink(0.2)))
        .on_press(move |s: &mut Deck| {
            if let Some(v) = s.tools.clip(id) {
                v.toggle()
            }
        });
    let mut marks = row().center_y().gap(8.);
    for (i, name) in [
        t!("media-set-start"),
        t!("media-set-end"),
        t!("common-reset"),
    ]
    .into_iter()
    .enumerate()
    {
        let disabled = match i {
            0 => v.duration() == 0. || v.player.time() + 0.1 >= b,
            1 => v.player.time() <= a + 0.1,
            _ => state.start == 0. && state.end.is_none(),
        };
        marks = marks.child(controls::constrained(
            controls::button(name).on_press(move |s: &mut Deck| {
                if let Some(v) = s.tools.clip(id) {
                    v.mark(i)
                }
            }),
            k,
            disabled,
            match i {
                0 => t!("media-seek-before-end"),
                1 => t!("media-seek-after-start"),
                _ => t!("media-no-loop-points"),
            },
        ))
    }
    vec![
        row()
            .w_full()
            .h(54.)
            .center_y()
            .justify_between()
            .child(play)
            .child(timeline(s, v, w - 156., 34.))
            .child(muted(format!(
                "{} / {}",
                stamp(v.player.time()),
                stamp(v.duration())
            ))),
        setting(
            &t!("media-section", from = stamp(a), to = stamp(b)),
            "",
            marks,
        ),
        setting(
            t!("media-overlay-controls"),
            "",
            controls::choice(
                k,
                "video-controls",
                &[t!("media-always"), t!("media-on-tap"), t!("media-hidden")],
                state.controls as usize,
                move |s, n| {
                    if let Some(v) = s.tools.clip(id) {
                        {
                            let mut state = v.state.lock().unwrap();
                            state.controls = n as u8;
                            state.revealed = None;
                        }
                        v.save()
                    }
                },
            ),
        ),
        setting(
            t!("media-at-end"),
            "",
            controls::choice(
                k,
                "at-end",
                &[t!("media-loop"), t!("media-stop-at-end")],
                (!state.repeat) as usize,
                move |s, i| {
                    if let Some(v) = s.tools.clip(id) {
                        v.state.lock().unwrap().repeat = i == 0;
                        v.save()
                    }
                },
            ),
        ),
    ]
}

pub fn scene(s: &mut Deck) {
    layout::media_scene(s);
    s.tools
        .assign(0, 21, vec![PathBuf::from("target/seek-check.mp4")]);
    std::thread::sleep(Duration::from_millis(650));
}

#[cfg(debug_assertions)]
pub fn check_scene() -> Deck {
    let mut s = init();
    layout::media_scene(&mut s);
    s.layouts[0][0].id = 901;
    s.layouts[0][1].id = 902;
    s.layouts[0][1].kind = 21;
    let path = std::env::current_dir()
        .unwrap()
        .join("target/seek-check.mp4");
    s.tools.assign(901, 21, vec![path]);
    s.tools.duplicate(901, 902);
    s
}

#[cfg(debug_assertions)]
pub fn check(s: &mut Deck, _: f64, tx: &mut Tx) -> bool {
    let v = s.tools.clip(901).unwrap();
    let other = s.tools.clip(902).unwrap();
    let t = v.player.time();
    v.tick();
    other.tick();
    match s.mixer {
        0 if v.duration() > 4. && other.duration() > 4. && t > 0.1 => {
            other.player.pause();
            other.seek(0.1, false);
            v.seek(0.55, false);
            s.mixer = 1
        }
        1 if t > 2.5 && t < 3.6 && other.player.time() < 1. => {
            let mut state = v.state.lock().unwrap();
            state.start = 1.;
            state.end = Some(3.75);
            state.repeat = false;
            s.mixer = 2
        }
        2 if v.snapshot().ended => {
            v.state.lock().unwrap().repeat = true;
            v.toggle();
            s.mixer = 3
        }
        3 if (0.95..2.).contains(&t) => {
            v.seek(0.70, false);
            s.mixer = 4
        }
        4 if t > 3.4 => s.mixer = 5,
        5 if (0.95..2.).contains(&t) && other.player.time() < 1. => {
            s.mixer = 6;
            tx.close_window()
        }
        _ => {}
    }
    if s.last.elapsed().as_secs() > 14 {
        tx.close_window()
    }
    let _ = fs::write(
        "playback-check.log",
        format!(
            "step {} {:?} time {} other {}",
            s.mixer,
            v.player.state(),
            t,
            other.player.time()
        ),
    );
    tx.wake_after(Duration::from_millis(32));
    true
}
