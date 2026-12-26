//! What happens between songs and to their sound: the equalizer, crossfade, the next
//! song in line and the sleep timer.
pub use margo_ui_kit::ytm::sound::*;

use super::touch::TOUCH;
use super::*;

pub const NAMES: [&str; 10] = [
    "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];
pub const RANGE: i8 = 12;
/// Seconds two songs can overlap.
pub const FADES: [u8; 5] = [0, 3, 6, 9, 12];

/// Ten sliders, one for each part of the sound from deep to high.
pub fn bands(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let pad = 16. * u;
    let step = (w - 2. * pad) / NAMES.len() as f32;
    let tall = h - 100. * u;
    const KNOB: f32 = 34.;
    let reach = tall - KNOB * u;
    let mut all = row().size(w, h).radius(16. * u).fill(ink(0.19)).center();
    for (i, name) in NAMES.iter().enumerate() {
        let level = m.prefs.eq[i];
        let y = reach * (1. - (level + RANGE) as f32 / (2 * RANGE) as f32);
        let middle = tall / 2.;
        let knob = y + KNOB / 2. * u;
        let x = step / 2. - 4. * u;
        let slider = el()
            .size(step, tall)
            .cursor(rune::Cursor::Pointer)
            .child(
                el().absolute(x, 0.)
                    .size(8. * u, tall)
                    .radius(4. * u)
                    .fill(ink(0.36)),
            )
            .child(
                el().absolute(x, middle.min(knob))
                    .size(8. * u, (middle - knob).abs())
                    .fill(charts::accent(s)),
            )
            .child(
                el().absolute(step / 2. - KNOB / 2. * u, y)
                    .size(KNOB * u, KNOB * u)
                    .radius(KNOB / 2. * u)
                    .fill(ink(1.)),
            )
            .label(t!("music-band", name = *name, level = format!("{level:+}")))
            .key(format!("ytm-eq-{i}"))
            .on_drag(move |s: &mut Deck, d, tx| {
                let m = &mut s.ytm;
                if d.phase == rune::Phase::Down {
                    d.data = m.prefs.eq[i].into();
                }
                let level = if d.cancelled || d.escaped {
                    d.data as i8
                } else {
                    let f = 1. - (d.y - KNOB / 2. * u) / (d.h - KNOB * u);
                    (f.clamp(0., 1.) * (2 * RANGE) as f32).round() as i8 - RANGE
                };
                if m.prefs.eq[i] != level {
                    m.prefs.eq[i] = level;
                    m.preferences()
                }
                if d.phase == rune::Phase::Up {
                    m.save()
                }
                tx.instant()
            });
        all = all.child(
            col()
                .size(step, h)
                .center()
                .gap(8. * u)
                .child(label(
                    if level == 0 {
                        "0".into()
                    } else {
                        format!("{level:+}")
                    },
                    19. * u,
                    ink(0.9),
                ))
                .child(slider)
                .child(label(*name, 19. * u, ink(0.76))),
        )
    }
    all
}

/// The sleep timer button in the player bar, with the time that is left.
pub fn sleep_button(s: &Deck, u: f32) -> El {
    let left = s.ytm.sleep_label();
    let color = if left.is_some() {
        charts::accent(s)
    } else {
        ink(0.82)
    };
    let mut b = col()
        .size(76. * u, 76. * u)
        .radius(20. * u)
        .center()
        .hover(ink(0.29))
        .press(ink(0.35))
        .role("button")
        .clickable()
        .focusable(true)
        .label(match &left {
            Some(left) => t!("music-sleep-left", left = left),
            None => t!("music-sleep-timer").into(),
        })
        .key("ytm-sleep")
        .child(icons::symbol("moon", 29. * u, color));
    if let Some(left) = left {
        b = b.child(label(left, 17. * u, color))
    }
    b.on_press(|s: &mut Deck| {
        let open = s.ytm.picker == Some(Picker::Sleep);
        s.ytm.picker = (!open).then_some(Picker::Sleep)
    })
}

fn sleep_tile(m: &State, i: usize, w: f32, h: f32, u: f32) -> El {
    let current = m.sleep.is_some() && m.sleep_choice == i;
    let name = language::named(SLEEP[i].0);
    let (fill, color) = if current {
        (blue(), themes::over(blue()))
    } else {
        (ink(0.29), ink(1.))
    };
    el().size(w, h)
        .center()
        .radius(18. * u)
        .fill(fill)
        .hover(if current { fill } else { ink(0.35) })
        .press(ink(0.42))
        .child(
            label(&name, 24. * u, color)
                .align(rune::Align::Center)
                .max_w(w - 20. * u)
                .wrap(),
        )
        .label(if current {
            t!("common-is-current", name = name)
        } else {
            name
        })
        .role("button")
        .focusable(true)
        .clickable()
        .key(format!("ytm-pick-{i}"))
        .on_press(move |s: &mut Deck| {
            s.ytm.picker = None;
            s.ytm.set_sleep(i)
        })
}

/// The sleep timer above its button. The player below stays in use.
pub fn panel(s: &Deck, w: f32, h: f32, u: f32) -> Option<El> {
    let m = &s.ytm;
    if m.picker != Some(Picker::Sleep) {
        return None;
    }
    let wide = (794. * u).min(w);
    let pad = 24. * u;
    let gap = 12. * u;
    let inner = wide - 2. * pad;
    let when: String = match m.sleep {
        None => t!("music-sleep-help").into(),
        Some(Sleep::AfterSong) => t!("music-sleep-after").into(),
        Some(Sleep::At(end)) => {
            let at = chrono::Local::now() + end.saturating_duration_since(Instant::now());
            t!("music-sleep-until", time = at.format("%H:%M").to_string())
        }
    };
    let room = inner - (TOUCH + 12.) * u;
    let head = row()
        .size(inner, 68. * u)
        .center_y()
        .gap(gap)
        .child(
            col()
                .w(room)
                .gap(4. * u)
                .child(label(t!("music-sleep-timer"), 28. * u, ink(1.)))
                .child(music::scrolling_label(&when, 21. * u, room, ink(0.82))),
        )
        .child(
            icon_button("close", t!("common-close"), TOUCH * u, false, |m| {
                m.picker = None
            })
            .fill(ink(0.29))
            .hover(ink(0.35))
            .press(ink(0.42))
            .key("ytm-picker-cancel"),
        );
    let size = (inner - 2. * gap) / 3.;
    let mut body = col()
        .size(wide, 0.)
        .px(pad)
        .py(20. * u)
        .gap(gap)
        .child(head);
    let mut high = 40. * u + 68. * u;
    for line in 0..2 {
        let tiles = (1..=3).map(|i| sleep_tile(m, 3 * line + i, size, 88. * u, u));
        body = body.child(row().gap(gap).children(tiles));
        high += gap + 88. * u
    }
    if m.sleep.is_some() {
        let off = key(t!("music-sleep-stop"), inner, 68. * u, false, |m| {
            m.picker = None;
            m.set_sleep(0)
        });
        body = body.child(off.key("ytm-pick-0"));
        high += gap + 68. * u
    }
    // In the settings its button is not in the player.
    let x = if m.settings {
        (w - wide) / 2.
    } else {
        (w - wide - 114. * u).max(0.)
    };
    let body = body
        .absolute(x, (h - high).max(0.))
        .size(wide, high)
        .radius(24. * u)
        .fill(ink(0.2))
        .border(1., ink(0.36))
        .shadow(14. * u, 60. * u, Color::BLACK.alpha(0.55))
        .on_press(|_: &mut Deck| {})
        .on_escape(|s: &mut Deck, _| s.ytm.picker = None)
        .key("ytm-sleep-panel");
    let around = el()
        .absolute(0., 0.)
        .size(w, h)
        .on_press(|s: &mut Deck| s.ytm.picker = None)
        .key("ytm-sleep-around");
    Some(
        el().absolute(0., 0.)
            .size(w, h)
            .child(around)
            .child(flair::come(body, [0., 60. * u], 0.)),
    )
}

/// The size of the sleep button must stay a comfortable target.
const _: () = assert!(TOUCH <= 76.);

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn player() -> Deck {
        let mut s = init();
        scene(&mut s);
        s
    }

    #[test]
    fn the_next_song_is_known_early() {
        let mut s = player();
        let m = &mut s.ytm;
        m.g = 1;
        m.ms = 100_000;
        m.line_up();
        assert_eq!(m.lined_up, None);
        m.ms = 206_000;
        m.line_up();
        assert_eq!(m.lined_up, Some((1, Some("1".into()), 0)));
        m.repeat = Repeat::One;
        m.line_up();
        assert_eq!(m.lined_up, Some((1, Some("0".into()), 0)));
        m.repeat = Repeat::Off;
        m.prefs.fade = 6;
        m.set_sleep(SLEEP.len() - 1);
        assert_eq!(m.lined_up, Some((1, None, 6)));
        m.set_sleep(0);
        m.index = m.queue.len() - 1;
        assert_eq!(m.upcoming(), None);
        m.repeat = Repeat::All;
        assert_eq!(m.upcoming(), Some(0));
        m.shuffle = true;
        assert_eq!(m.upcoming(), None);
        m.index = 0;
        m.queue[1].explicit = true;
        m.prefs.content.clean = true;
        assert_eq!(m.upcoming(), Some(2));
        m.repeat = Repeat::Off;
        m.prefs.advance = false;
        assert_eq!(m.upcoming(), None);
    }

    #[test]
    fn sleep_lowers_the_volume_and_pauses() {
        let mut s = player();
        let m = &mut s.ytm;
        m.set_sleep(1);
        m.tick();
        assert!(m.ducked.is_none() && !m.dozing());
        assert_eq!(m.sleep_label().unwrap(), "15 min");
        m.sleep = Some(Sleep::At(Instant::now() + Duration::from_secs(6)));
        m.tick();
        assert!((m.ducked.unwrap() - 0.25).abs() < 0.03 && m.dozing());
        m.sleep = Some(Sleep::At(Instant::now()));
        m.tick();
        assert!(m.playback == Playback::Paused);
        assert!(m.sleep.is_none() && m.ducked.is_none());
    }

    #[test]
    fn sleep_can_wait_for_the_song() {
        let mut s = player();
        let m = &mut s.ytm;
        m.g = 4;
        m.set_sleep(SLEEP.len() - 1);
        m.receive(json!({"g":4,"state":"end"}));
        assert!(m.index == 0 && m.playback == Playback::Idle && m.sleep.is_none());
        m.receive(json!({"g":4,"state":"end"}));
        assert_eq!(m.index, 1);
    }
}
