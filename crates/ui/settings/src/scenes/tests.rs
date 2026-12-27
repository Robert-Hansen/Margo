use super::*;

fn deck() -> Deck {
    let mut s = init();
    assert!(s.layouts.len() > 1);
    s.scenes.scenes[0] = Scene {
        on: true,
        screen: Some(1),
        volume: Some(50),
        lights: Some(Lights::all(30)),
        ..Default::default()
    };
    s.data.channels = vec![telemetry::Channel {
        id: "Output:1".into(),
        level: 0.8,
        ..Default::default()
    }];
    s
}

fn seconds(s: &mut Deck, facts: &Facts, n: usize) {
    (0..n).for_each(|_| follow(s, facts))
}

fn during([game, call]: [bool; 2]) -> Facts {
    Facts {
        game,
        call,
        ..Default::default()
    }
}

/// A minute of a day with the sun from seven to sixteen.
fn at(hour: u16) -> Facts {
    Facts {
        minute: hour * 60,
        sun: Some([7 * 60, 16 * 60]),
        ..Default::default()
    }
}

#[test]
fn a_game_changes_the_screen_and_puts_it_back() {
    let mut s = deck();
    s.scenes.scenes[0].dim = true;
    let (yes, no) = (during([true, false]), during([false; 2]));
    seconds(&mut s, &yes, 2);
    // A short blink does nothing.
    seconds(&mut s, &no, 1);
    seconds(&mut s, &yes, 2);
    assert_eq!(s.page, 0);
    seconds(&mut s, &yes, 1);
    assert_eq!(s.page, 1);
    assert!(s.strip.forced);
    assert_eq!(s.scenes.before.volume, Some(("Output:1".into(), 0.8)));
    seconds(&mut s, &no, 3);
    assert!(s.page == 0 && !s.strip.forced);
    // A screen that was chosen during the game stays.
    seconds(&mut s, &yes, 3);
    select_page(&mut s, 0);
    seconds(&mut s, &no, 3);
    assert_eq!(s.page, 0);
    s.scenes.scenes[0].on = false;
    seconds(&mut s, &yes, 5);
    assert!(!s.scenes.now[0].active);
}

#[test]
fn turning_it_off_during_a_game_ends_it() {
    let mut s = deck();
    let yes = during([true, false]);
    seconds(&mut s, &yes, 3);
    assert_eq!(s.page, 1);
    change(&mut s, 0, |v| v.on = false);
    seconds(&mut s, &yes, 3);
    assert_eq!(s.page, 0);
}

#[test]
fn the_highest_one_counts_for_each_thing() {
    let mut s = deck();
    s.scenes.scenes[1] = Scene {
        on: true,
        when: When::Call,
        volume: Some(25),
        ..Default::default()
    };
    seconds(&mut s, &during([true; 2]), 3);
    // The call is above, but has no wish for the screen.
    assert_eq!(s.scenes.wish.volume, Some((25, true)));
    assert_eq!(s.page, 1);
    // The game goes on after the call, and the first volume is remembered.
    seconds(&mut s, &during([true, false]), 3);
    assert_eq!(s.scenes.wish.volume, Some((50, true)));
    assert_eq!(s.scenes.before.volume, Some(("Output:1".into(), 0.8)));
    seconds(&mut s, &during([false; 2]), 3);
    assert_eq!((&s.scenes.wish, s.page), (&Wish::default(), 0));
}

#[test]
fn a_rule_above_keeps_the_screen() {
    let mut s = deck();
    profiles::scene(&mut s);
    s.profiles.apps.focused = "Code.exe".into();
    seconds(&mut s, &during([true, false]), 3);
    assert_eq!(s.page, 1, "the game is above the rule");
    seconds(&mut s, &during([false; 2]), 3);
    let mut lines = s.profiles.book.lines();
    lines.reverse();
    s.profiles.book.arrange(&lines);
    seconds(&mut s, &during([true, false]), 3);
    assert_eq!(s.page, 0);
    assert_eq!(s.scenes.wish.volume, Some((50, true)));
}

fn night(s: &mut Deck) {
    s.scenes = State::of(vec![Scene {
        on: true,
        when: When::Night,
        screen: Some(1),
        theme: Some("night-drive".into()),
        ..Default::default()
    }]);
    s.profiles.book.fit(1)
}

#[test]
fn a_theme_stands_in_until_the_sun_rises() {
    let mut s = deck();
    let own = [0, 1].map(|p| themes::of(&s, p));
    night(&mut s);
    seconds(&mut s, &at(15), 3);
    seconds(&mut s, &at(17), 3);
    assert_eq!(s.page, 1);
    assert!(
        [0, 1]
            .iter()
            .all(|p| themes::of(&s, *p).is_some_and(|t| t.slug() == "night-drive"))
    );
    seconds(&mut s, &at(8), 3);
    assert_eq!([0, 1].map(|p| themes::of(&s, p)), own);
    assert_eq!(s.page, 0);
}

#[test]
fn a_start_at_night_leaves_the_screen_alone() {
    let mut s = deck();
    night(&mut s);
    seconds(&mut s, &at(20), 5);
    assert_eq!(s.page, 0);
    assert!(s.scenes.wish.theme.is_some());
}

#[test]
fn the_lights_come_back_as_they_were() {
    let mut s = deck();
    let lamps = |s: &Deck| {
        let hub = s.links.lock().unwrap();
        hub.lamps
            .rows
            .iter()
            .map(|l| (l.on, l.level))
            .collect::<Vec<_>>()
    };
    *s.links.lock().unwrap() = links::Hub::sample();
    let before = lamps(&s);
    let id = s.links.lock().unwrap().lamps.rows[0].id.clone();
    s.scenes.scenes[0].lights = Some(Lights {
        level: 35,
        lamp: Some(id),
    });
    seconds(&mut s, &during([true, false]), 3);
    let now = lamps(&s);
    assert_eq!(now[0], (true, Some(35.)));
    assert_eq!(now[1..], before[1..]);
    seconds(&mut s, &during([false; 2]), 3);
    assert_eq!(lamps(&s)[0].0, before[0].0);
}

#[test]
fn a_message_waits_until_somebody_saw_it() {
    let mut s = deck();
    s.scenes.scenes[0].tell = true;
    assert!(need(&s).is_none());
    for _ in 0..2 {
        seconds(&mut s, &during([true, false]), 3);
        seconds(&mut s, &during([false; 2]), 3);
    }
    // The same line has one message, the newest.
    assert_eq!(s.scenes.told.len(), 1);
    assert_eq!(need(&s).unwrap().title, t!("scenes-when-game"));
}

#[test]
fn lines_are_added_and_removed() {
    let mut s = init();
    profiles::scene(&mut s);
    let before = s.profiles.book.lines();
    add(&mut s);
    assert_eq!(s.scenes.open, Some(2));
    let lines = s.profiles.book.lines();
    assert_eq!(lines[..before.len()], before);
    assert_eq!(lines.last(), Some(&profiles::Line::Event(2)));
    change(&mut s, 2, |v| v.when = When::Meeting(7));
    // The one behind it gets its number.
    remove(&mut s, 0);
    assert_eq!(s.scenes.scenes[1].when, When::Meeting(7));
    let lines = s.profiles.book.lines();
    assert_eq!(lines.len(), before.len());
    assert_eq!(lines.last(), Some(&profiles::Line::Event(1)));
}

#[test]
fn every_line_says_what_it_waits_for() {
    let mut s = init();
    automation::scene(&mut s);
    let mut all = s.scenes.scenes.clone();
    for when in [When::Time(1, 2), When::Day, When::Home, When::Away] {
        all.push(Scene {
            when,
            ..Default::default()
        })
    }
    for name in ["", "chrome.exe"] {
        all.push(Scene {
            when: When::App(name.into()),
            ..Default::default()
        })
    }
    let mut words: Vec<_> = all.iter().map(|v| sentence(&s, v)).collect();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), all.len(), "{words:?}");
}
