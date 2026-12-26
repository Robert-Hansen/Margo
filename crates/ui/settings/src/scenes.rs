//! What happens by itself when a game starts or a call begins: another screen, another
//! volume, a dark display and the lights at home.
pub use margo_ui_profiles::scenes::*;

use super::*;

const LEVELS: [u8; 5] = [10, 25, 50, 75, 100];
/// Brightness of the lights in percent, where zero is off.
const LIGHTS: [u8; 3] = [0, 30, 100];
/// Seconds a change has to last. Calls and games blink out for a moment now and then.
const SETTLE: u8 = 3;

fn set_volume(id: &str, level: f32) {
    if let Some((_, tx)) = FEED.get() {
        let _ = tx.send(telemetry::Change::Level(id.into(), Some(level)));
    }
}

fn show(s: &mut Deck, page: usize) {
    if page >= s.layouts.len() || page == s.page || profiles::busy(s) {
        return;
    }
    if (2..SETUP).contains(&s.panel) {
        s.panel = page + 2
    }
    select_page(s, page)
}

/// What the events of now want. Where several do, the highest in the list counts.
fn wish(s: &Deck) -> Wish {
    let mut wish = Wish::default();
    let book = &s.profiles.book;
    for line in book.lines() {
        let profiles::Line::Event(i) = line else {
            continue;
        };
        let v = &s.scenes.scenes[i];
        if !s.scenes.active[i] {
            continue;
        }
        // A rule above it already says what is on the display.
        if !book.above(i, &s.profiles.apps) {
            wish.screen = wish.screen.or(v.screen.map(|p| (p, v.back)))
        }
        wish.volume = wish.volume.or(v.volume.map(|l| (l, v.back)));
        wish.lights = wish.lights.or(v.lights.map(|l| (l, v.back)));
        wish.dim |= v.dim
    }
    wish
}

/// Changes what is different from before, and puts back what nothing changes any more.
fn settle(s: &mut Deck) {
    let new = wish(s);
    let old = std::mem::replace(&mut s.scenes.wish, new);
    if new == old {
        return;
    }
    if new.screen != old.screen {
        if let Some((page, _)) = new.screen {
            if old.screen.is_none() {
                s.scenes.before.page = Some((s.profile, s.page))
            }
            show(s, page)
        } else if let Some((page, back)) = old.screen
            && let Some((profile, before)) = s.scenes.before.page.take()
            // Leave a screen alone that someone chose in the meantime.
            && (back && profile == s.profile && page == s.page)
        {
            show(s, before)
        }
    }
    if new.volume != old.volume {
        if let Some((level, _)) = new.volume {
            if let Some(c) = s.data.channels.iter().find(|c| c.id.starts_with("Output:")) {
                let now = (c.id.clone(), c.level);
                set_volume(&c.id, f32::from(level) / 100.);
                if old.volume.is_none() {
                    s.scenes.before.volume = Some(now)
                }
            }
        } else if let Some((id, level)) = s.scenes.before.volume.take()
            && old.volume.is_some_and(|v| v.1)
        {
            set_volume(&id, level)
        }
    }
    if new.lights != old.lights {
        let mut hub = s.links.lock().unwrap();
        if let Some((level, _)) = new.lights {
            if old.lights.is_none() {
                s.scenes.before.lit = hub.lit()
            }
            let _ = hub.all(level > 0, (level > 0).then_some(f32::from(level)));
        } else if let Some((level, true)) = old.lights {
            let lit = s.scenes.before.lit;
            if lit || level > 0 {
                let _ = hub.all(lit, lit.then_some(100.));
            }
        }
    }
    if new.dim != old.dim {
        s.strip.forced = new.dim
    }
}

/// Runs once a second on the controller.
pub fn tick(s: &mut Deck) {
    let now = [game::playing(), s.links.lock().unwrap().call];
    follow(s, now)
}

pub fn follow(s: &mut Deck, now: [bool; 2]) {
    for (i, now) in now.into_iter().enumerate() {
        let on = now && s.scenes.scenes[i].on;
        if on == s.scenes.active[i] {
            s.scenes.changing[i] = 0;
            continue;
        }
        s.scenes.changing[i] += 1;
        if s.scenes.changing[i] >= SETTLE {
            s.scenes.changing[i] = 0;
            s.scenes.active[i] = on
        }
    }
    settle(s)
}

pub fn change(s: &mut Deck, i: usize, edit: impl Fn(&mut Scene)) {
    edit(&mut s.scenes.scenes[i]);
    if profiles::stored()
        && profiles::write(0, FILE, &serde_json::to_vec(&s.scenes.scenes).unwrap()).is_err()
    {
        s.status = t!("scenes-not-saved").into()
    }
}

/// What event `i` changes.
pub fn settings(s: &Deck, i: usize, w: f32, k: &Kit) -> El {
    let v = s.scenes.scenes[i];
    let pick = |key, names: &[&str], now: Option<usize>, set: fn(&mut Scene, Option<usize>)| {
        controls::choice_action(k, key, names, now.map_or(0, |n| n + 1), move |s, n| {
            change(s, i, |v| set(v, n.checked_sub(1)))
        })
    };
    let help = [t!("scenes-game-help"), t!("scenes-call-help")][i];
    let mut rows = vec![muted(help).w_full().wrap().py(12.)];
    let mut names = vec![t!("scenes-keep").to_owned()];
    names.extend((0..s.layouts.len().min(6)).map(|p| {
        let name = display_name(s, p);
        if name.chars().count() > 10 {
            t!("screens-number", number = p + 1)
        } else {
            name
        }
    }));
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    rows.push(setting(
        t!("common-screen"),
        "",
        pick("scene-screen", &names, v.screen, |v, n| v.screen = n),
    ));
    rows.push(setting(
        t!("common-volume"),
        "",
        pick(
            "scene-volume",
            &[t!("scenes-keep"), "10%", "25%", "50%", "75%", "100%"],
            v.volume.and_then(|l| LEVELS.iter().position(|n| *n == l)),
            |v, n| v.volume = n.map(|n| LEVELS[n]),
        ),
    ));
    rows.push(setting(
        t!("common-touch-display"),
        t!("scenes-touch-display-help"),
        pick(
            "scene-dim",
            &[t!("scenes-keep"), t!("scenes-dim")],
            v.dim.then_some(0),
            |v, n| v.dim = n.is_some(),
        ),
    ));
    rows.push(setting(
        t!("widgets-lights"),
        t!("scenes-lights-help"),
        pick(
            "scene-lights",
            &[
                t!("scenes-keep"),
                t!("common-off"),
                "30%",
                t!("scenes-full"),
            ],
            v.lights.and_then(|l| LIGHTS.iter().position(|n| *n == l)),
            |v, n| v.lights = n.map(|n| LIGHTS[n]),
        ),
    ));
    rows.push(setting(
        t!("scenes-back"),
        "",
        controls::toggle(t!("scenes-back"), v.back)
            .on_toggle(move |s: &mut Deck| change(s, i, |v| v.back = !v.back))
            .build(k)
            .key("scene-back"),
    ));
    group(w, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck() -> Deck {
        let mut s = init();
        assert!(s.layouts.len() > 1);
        s.scenes.scenes[0] = Scene {
            on: true,
            screen: Some(1),
            volume: Some(50),
            lights: Some(30),
            ..Default::default()
        };
        s.data.channels = vec![telemetry::Channel {
            id: "Output:1".into(),
            level: 0.8,
            ..Default::default()
        }];
        s
    }

    fn seconds(s: &mut Deck, now: [bool; 2], n: usize) {
        (0..n).for_each(|_| follow(s, now))
    }

    #[test]
    fn a_game_changes_the_screen_and_puts_it_back() {
        let mut s = deck();
        s.scenes.scenes[0].dim = true;
        let (yes, no) = ([true, false], [false; 2]);
        seconds(&mut s, yes, 2);
        // A short blink does nothing.
        seconds(&mut s, no, 1);
        seconds(&mut s, yes, 2);
        assert_eq!(s.page, 0);
        seconds(&mut s, yes, 1);
        assert_eq!(s.page, 1);
        assert!(s.strip.forced);
        assert_eq!(s.scenes.before.volume, Some(("Output:1".into(), 0.8)));
        seconds(&mut s, no, 3);
        assert!(s.page == 0 && !s.strip.forced);
        // A screen that was chosen during the game stays.
        seconds(&mut s, yes, 3);
        select_page(&mut s, 0);
        seconds(&mut s, no, 3);
        assert_eq!(s.page, 0);
        s.scenes.scenes[0].on = false;
        seconds(&mut s, yes, 5);
        assert!(!s.scenes.active[0]);
    }

    #[test]
    fn turning_it_off_during_a_game_ends_it() {
        let mut s = deck();
        seconds(&mut s, [true, false], 3);
        assert_eq!(s.page, 1);
        change(&mut s, 0, |v| v.on = false);
        seconds(&mut s, [true, false], 3);
        assert_eq!(s.page, 0);
    }

    #[test]
    fn the_highest_one_counts_for_each_thing() {
        let mut s = deck();
        s.scenes.scenes[1] = Scene {
            on: true,
            volume: Some(25),
            ..Default::default()
        };
        seconds(&mut s, [true; 2], 3);
        // The call is above, but has no wish for the screen.
        assert_eq!(s.scenes.wish.volume, Some((25, true)));
        assert_eq!(s.page, 1);
        // The game goes on after the call, and the first volume is remembered.
        seconds(&mut s, [true, false], 3);
        assert_eq!(s.scenes.wish.volume, Some((50, true)));
        assert_eq!(s.scenes.before.volume, Some(("Output:1".into(), 0.8)));
        seconds(&mut s, [false; 2], 3);
        assert_eq!((s.scenes.wish, s.page), (Wish::default(), 0));
    }

    #[test]
    fn a_rule_above_keeps_the_screen() {
        let mut s = deck();
        profiles::scene(&mut s);
        s.profiles.apps.focused = "Code.exe".into();
        seconds(&mut s, [true, false], 3);
        assert_eq!(s.page, 1, "the game is above the rule");
        seconds(&mut s, [false; 2], 3);
        let mut lines = s.profiles.book.lines();
        lines.reverse();
        s.profiles.book.arrange(&lines);
        seconds(&mut s, [true, false], 3);
        assert_eq!(s.page, 0);
        assert_eq!(s.scenes.wish.volume, Some((50, true)));
    }
}
