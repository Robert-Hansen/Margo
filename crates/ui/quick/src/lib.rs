//! The panel that is pulled down from the top edge of the display: the screens, the sound and
//! what people want at once, whatever widgets are on the screen.
use controls::Feedback;
use margo_ui_board::*;
use rune::{El, Phase, Tx, col, el, row};

/// How high the edge is that a finger pulls at. It lies above the widgets.
const EDGE: f32 = 13.;
const TILE: f32 = 226.;
const ROUND: f32 = 28.;

/// The shape of the panel on a display of this size. `u` is what one unit measures.
struct Shape {
    u: f32,
    w: f32,
    h: f32,
    /// Screens and sound lie beside each other.
    wide: bool,
}

fn shape(w: f32, h: f32) -> Shape {
    let wide = w > h * 2.4;
    let (across, down) = if wide { (1100., 304.) } else { (518., 590.) };
    let u = (w / (across + 60.)).min(h / (down + 20.));
    Shape {
        u,
        w: across * u,
        h: down * u,
        wide,
    }
}

pub fn open(s: &mut Deck) {
    s.quick.open = true;
    settle(s, 0.)
}

pub fn close(s: &mut Deck) {
    s.quick.open = false
}

/// Lets the panel go to its place, at once if nothing should move.
fn settle(s: &Deck, y: f32) {
    if s.chart_settings.still {
        s.quick.place.snap([0., y]);
    } else {
        s.quick.place.set([0., y]);
    }
}

/// The edge at the top. Downwards it brings the panel, sideways the next screen.
pub fn edge(s: &Deck, w: f32, h: f32) -> Option<El> {
    if s.access.viewer || s.folder.open.is_some() {
        return None;
    }
    let Shape { u, h: high, .. } = shape(w, h);
    let slop = (10. * u).clamp(7., 16.);
    let edge = el()
        .key("quick-edge")
        .absolute(0., 0.)
        .size(w, EDGE * u)
        .label(t!("quick-title"))
        .on_drag(move |s: &mut Deck, d, tx| {
            if d.data_xy[1] == 0. && d.dx.hypot(d.dy) > slop {
                d.data_xy[1] = if d.dy > d.dx.abs() { 1. } else { -1. }
            }
            if d.data_xy[1] != 1. {
                return page_drag(s, d, tx, layout::unit(w, h), &|_| {});
            }
            if d.cancelled || d.escaped {
                return close(s);
            }
            if d.phase == Phase::Up {
                if d.dy > high * 0.25 || d.velocity[1] > high {
                    open(s)
                } else {
                    close(s)
                }
                return;
            }
            s.quick.place.snap([0., (d.dy - high).min(0.)]);
            if s.quick.open {
                tx.live_only()
            } else {
                s.quick.open = true
            }
        })
        .touch_drags_at_once();
    Some(edge)
}

pub fn draw(s: &Deck, w: f32, h: f32) -> Option<El> {
    if !s.quick.open || s.access.viewer {
        return None;
    }
    let v = shape(w, h);
    let u = v.u;
    let shade = el()
        .key("quick-shade")
        .absolute(0., 0.)
        .size(w, h)
        .fill(ink(0.).alpha(0.62))
        .label(t!("common-close"))
        .on_press(close);
    let panel = themes::outside(|| {
        let body = if v.wide {
            row()
                .gap(36. * u)
                .child(screens(s, u))
                .child(rest(s, 546. * u, u))
        } else {
            col()
                .gap(22. * u)
                .child(screens(s, u))
                .child(rest(s, (2. * TILE + 10.) * u, u))
        };
        col()
            .key("quick-panel")
            // The upper corners are above the display.
            .absolute((w - v.w) / 2., -ROUND * u)
            .size(v.w, v.h + ROUND * u)
            .px(28. * u)
            .pt((18. + ROUND) * u)
            .radius(ROUND * u)
            .fill(ink(0.21))
            .border(1., ink(0.38))
            // A tap beside the buttons does not reach what is behind.
            .on_press(|_: &mut Deck| {})
            .child(body)
            .child(handle(&v))
            .live_offset(s.quick.place.smooth(rune::Spring::new(0.32, 0.)))
    });
    Some(
        el().key("quick")
            .absolute(0., 0.)
            .size(w, h)
            .transition(rune::Transition::opacity())
            .child(shade)
            .child(panel),
    )
}

/// Pushes the panel up again. A tap does the same.
fn handle(v: &Shape) -> El {
    let (u, high) = (v.u, v.h);
    el().absolute(0., high + (ROUND - 34.) * u)
        .size(v.w, 34. * u)
        .center()
        .key("quick-handle")
        .role("button")
        .label(t!("common-close"))
        .cursor(rune::Cursor::Pointer)
        .child(
            el().size(60. * u, 5. * u)
                .radius(2.5 * u)
                .fill(ink(0.62))
                .inert(),
        )
        .on_drag(move |s: &mut Deck, d, tx| {
            let still = d.dx.hypot(d.dy) < 8. * u;
            if d.cancelled || d.escaped {
                settle(s, 0.);
            } else if d.phase == Phase::Up {
                if still || d.dy < -high * 0.2 || d.velocity[1] < -high {
                    return close(s);
                }
                settle(s, 0.);
            } else {
                s.quick.place.snap([0., d.dy.min(0.)]);
            }
            tx.live_only()
        })
        .touch_drags_at_once()
}

fn heading(text: &str, u: f32) -> El {
    label(text, 15. * u, ink(1.))
}

/// Something to press, with the answer to a finger that all of them have.
fn pressable(part: El, key: impl Into<String>, name: &str) -> El {
    part.hover(ink(0.6).alpha(0.14))
        .press(ink(0.7).alpha(0.24))
        .feedback()
        .cursor(rune::Cursor::Pointer)
        .focusable(true)
        .key(key.into())
        .role("button")
        .label(name.to_owned())
}

/// How high the list of screens is.
const LIST: f32 = 200.;

/// Two screens beside each other. More than four scroll.
fn screens(s: &Deck, u: f32) -> El {
    let w = 2. * TILE + 10.;
    let mut rows = col()
        .w(w * u)
        .h(LIST * u)
        .gap(10. * u)
        .key("quick-screens")
        .scroll(rune::ScrollSpec::default())
        .on_scroll_offset_state(|s: &mut Deck, pos, _| s.quick.offset = pos.offset[1]);
    let all: Vec<usize> = (0..s.layouts.len()).collect();
    for (n, pair) in all.chunks(2).enumerate() {
        let high = 105. * u;
        let seen = screens::near(n as f32 * high, high, s.quick.offset, LIST * u);
        let mut line = row().gap(10. * u);
        for &i in pair {
            line = line.child(tile(s, i, u, seen))
        }
        rows = rows.child(line)
    }
    let profile = t!("profiles-to-profile", name = s.quick.profile);
    let head = row()
        .w(w * u)
        .center_y()
        .gap(12. * u)
        .child(heading(t!("common-screens"), u))
        .child(el().grow(1.))
        .child(fitted(&profile, 14. * u, 300. * u, ink(0.8)));
    col().w(w * u).gap(10. * u).child(head).child(rows)
}

/// `seen` is off for a screen that is scrolled out of view.
fn tile(s: &Deck, i: usize, u: f32, seen: bool) -> El {
    let here = i == s.page;
    let name = display_name(s, i);
    let (w, h) = ((TILE - 16.) * u, 59. * u);
    let part = col()
        .size(TILE * u, 95. * u)
        .pt(7. * u)
        .gap(5. * u)
        .items_center()
        .radius(14. * u)
        .fill(ink(0.28))
        .border(2. * u, ink(1.).alpha(if here { 1. } else { 0. }));
    pressable(part, format!("quick-screen-{i}"), &name)
        .a11y_selected(here)
        .child(
            el().size(w, h)
                .clip_rounded(8. * u)
                .children(seen.then(|| layout::thumbnail(s, i, w, h, "quick"))),
        )
        .child(fitted(&name, 14. * u, w, ink(1.)))
        .on_press(move |s: &mut Deck| {
            change_screen(s, i);
            s.swipe.position(i, 0., Some(0.));
            close(s)
        })
}

fn rest(s: &Deck, w: f32, u: f32) -> El {
    let mut sound = col()
        .w(w)
        .gap(6. * u)
        .child(heading(t!("music-page-sound"), u).mb(4. * u));
    for (prefix, name, none) in [
        ("Output:", t!("mixer-speakers"), t!("mixer-no-output")),
        ("Input:", t!("mixer-microphone"), t!("mixer-no-microphone")),
    ] {
        let found = s.data.channels.iter().find(|c| c.id.starts_with(prefix));
        sound = sound.child(match found {
            Some(ch) => level(s, ch, name, w, u),
            None => row()
                .h(56. * u)
                .center_y()
                .child(label(none, 14. * u, ink(0.76))),
        })
    }
    sound.child(actions(s, w, u).mt(8. * u))
}

/// A press on the symbol mutes, and the bar beside it sets how loud it is.
fn level(s: &Deck, ch: &telemetry::Channel, name: &str, w: f32, u: f32) -> El {
    let input = ch.id.starts_with("Input:");
    let glyph = match (input, ch.muted) {
        (false, false) => "speaker",
        (false, true) => "silent",
        (true, false) => "mic",
        (true, true) => "mic-off",
    };
    let id = ch.id.clone();
    let part = el()
        .size(56. * u, 56. * u)
        .center()
        .radius(16. * u)
        .fill(ink(0.28));
    let key = if input { "quick-mic" } else { "quick-mute" };
    let mute = pressable(part, key, name)
        .role("switch")
        .a11y_selected(!ch.muted)
        .child(icons::symbol(glyph, 24. * u, ink(1.)))
        .on_press(move |s: &mut Deck| {
            if let Some(ch) = s.data.channels.iter_mut().find(|c| c.id == id) {
                ch.muted = !ch.muted;
            }
            if let Some((_, send)) = FEED.get() {
                let _ = send.send(telemetry::Change::Level(id.clone(), None));
            }
        });
    let bar = w - (56. + 54. + 28.) * u;
    let now = s.adjusting.as_ref().filter(|(key, _)| *key == ch.id);
    let level = now.map_or(ch.level, |v| v.1);
    row()
        .w(w)
        .h(56. * u)
        .gap(14. * u)
        .center_y()
        .child(mute)
        .child(dashboard::slider(s, ch, 0.8 * u, blue(), false, bar))
        .child(
            row()
                .w(54. * u)
                .child(label(format!("{:.0}%", level * 100.), 15. * u, ink(1.))),
        )
}

type Act = fn(&mut Deck, &mut Tx);

fn edit(s: &mut Deck, tx: &mut Tx) {
    close(s);
    tx.animated();
    layout::touch::begin(s)
}

fn lights(s: &mut Deck, _: &mut Tx) {
    let mut hub = s.links.lock().unwrap();
    let on = !hub.lit();
    let _ = hub.all(on, None);
}

/// Until somebody touches the display.
fn dim(s: &mut Deck, tx: &mut Tx) {
    close(s);
    tx.animated();
    (s.strip.forced, s.strip.dim) = (true, true);
    if let Some(c) = &s.controller {
        c.update(|d, _| (d.strip.forced, d.strip.dim) = (true, true))
    }
}

fn desktop(s: &mut Deck, _: &mut Tx) {
    close(s);
    match &s.controller {
        Some(c) => c.update(|d, _| stop(d)),
        None => stop(s),
    }
}

fn actions(s: &Deck, w: f32, u: f32) -> El {
    let (ready, lit) = {
        let hub = s.links.lock().unwrap();
        (hub.lights_ready(), hub.lit())
    };
    let mut all: Vec<(&str, &str, &str, Act)> =
        vec![("quick-edit", "pen", t!("prefs-edit-screen"), edit)];
    if ready {
        let name = if lit {
            t!("folder-lights-off")
        } else {
            t!("folder-lights-on")
        };
        all.push(("quick-lights", "sun", name, lights))
    }
    all.push(("quick-dim", "moon", t!("scenes-dim"), dim));
    all.push(("quick-desktop", "monitor", t!("quick-desktop"), desktop));
    let n = all.len() as f32;
    let wide = (w - 10. * u * (n - 1.)) / n;
    let mut line = row().w(w).gap(10. * u);
    for (key, glyph, name, act) in all {
        let part = col()
            .size(wide, 84. * u)
            .center()
            .gap(7. * u)
            .radius(16. * u)
            .fill(ink(0.28));
        line = line.child(
            pressable(part, key, name)
                .child(icons::symbol(glyph, 24. * u, ink(1.)))
                .child(fitted(name, 14. * u, wide - 12. * u, ink(1.)))
                .on_press(act),
        )
    }
    line
}

/// The panel on the open screen, for pictures.
pub fn scene(s: &mut Deck) {
    s.quick.open = true;
    s.quick.profile = t!("common-default").into();
    s.quick.place.snap([0., 0.]);
}

#[cfg(test)]
mod tests;
