//! The search of Preferences finds every setting and leads to it.
use crate::*;
use finder::Entry;
use rune::{Key, KeyEvent, Runtime};

const PAGES: [usize; 11] = [
    THEMES,
    PREFS,
    0,
    1,
    SAVERS,
    CONNECTIONS,
    PROFILES,
    SHORTCUTS,
    BACKUP,
    UPDATES,
    ABOUT,
];

fn window(s: Deck) -> Runtime<Deck> {
    let mut rt = Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.frame(0.);
    rt
}

fn preferences() -> Runtime<Deck> {
    let mut s = init();
    prefs::open(&mut s);
    window(s)
}

fn settle(rt: &mut Runtime<Deck>) {
    for _ in 0..12 {
        rt.frame(0.05);
    }
}

fn press(rt: &mut Runtime<Deck>, key: Key) {
    send(rt, key);
    settle(rt)
}

fn send(rt: &mut Runtime<Deck>, key: Key) {
    let mut ev = KeyEvent {
        key,
        mods: Default::default(),
    };
    ev.mods.cmd = matches!(ev.key, Key::Command(_));
    rt.key(ev);
}

/// Search like somebody at a keyboard, who does not wait before typing.
fn seek(rt: &mut Runtime<Deck>, text: &str) {
    send(rt, Key::Command('f'));
    rt.frame(0.05);
    press(rt, Key::Text(text.into()))
}

fn entries(s: &Deck) -> Vec<Entry> {
    prefs::entries(s, &controls::kit(false), 800., 600.)
}

fn found(s: &Deck, text: &str) -> Vec<Entry> {
    finder::matches(entries(s), text, |id| prefs::page_name(id).0)
}

/// Everything turned on that brings more settings.
fn full(s: &mut Deck) {
    automation::scene(s);
    s.scenes.open = Some(0);
    s.profiles.all = true;
    s.access.tips = 3;
    s.strip.minutes = 10;
    connections::scenes::list(s);
}

/// Looks in every language at the same time, as each has names and keys of its own.
fn everywhere(look: fn()) {
    std::thread::scope(|scope| {
        for (tag, _) in language::all() {
            scope.spawn(move || {
                language::choose(tag);
                look()
            });
        }
    })
}

#[test]
fn every_control_belongs_to_something_the_search_finds() {
    everywhere(controls_are_known)
}

fn controls_are_known() {
    let mut missing = Vec::new();
    for page in PAGES {
        // Only one page has tabs.
        for tab in 0..if page == SHORTCUTS { 3 } else { 1 } {
            let mut s = init();
            profiles::scene(&mut s);
            full(&mut s);
            s.displays = vec![rune::Display {
                id: None,
                name: Some("EDGE".into()),
                position: (0, 0),
                size: (2560, 720),
                primary: false,
                scale: 1.,
            }];
            prefs::go(&mut s, page);
            s.commands.tab = tab;
            s.commands.unfolded = true;
            let all = entries(&s);
            let root = format!("prefs-page-{page}/");
            let rt = window(s);
            let mut count = 0;
            for e in rt.elements().into_iter().filter(|e| e.focusable) {
                let Some((_, path)) = e.path.split_once(&root) else {
                    continue;
                };
                count += 1;
                // The buttons that send a form stand below its fields, without a name.
                let sends = [t!("common-connect"), t!("common-save")]
                    .map(Some)
                    .contains(&e.accessible_name.as_deref());
                let known = all
                    .iter()
                    .filter(|i| i.place.page == page && !i.place.key.is_empty())
                    .any(|i| path.contains(&i.place.key));
                if !known && !sends {
                    missing.push(format!("{page}: {:?} at {path}", e.accessible_name))
                }
            }
            assert!(count > 0, "nothing on {page}");
        }
    }
    assert!(
        missing.is_empty(),
        "Draw these with `controls::setting` or wrap them in `finder::findable`:\n{}",
        missing.join("\n")
    );
}

#[test]
fn settings_that_are_hidden_now_are_found_too() {
    everywhere(hidden_is_found)
}

fn hidden_is_found() {
    let mut plain = init();
    automation::scene(&mut plain);
    let mut s = init();
    full(&mut s);
    for e in entries(&s) {
        let hits = found(&plain, &e.name);
        let there = hits.iter().any(|hit| hit.place.page == e.place.page);
        assert!(there, "{} is not found while it is hidden", e.name);
    }
}

#[test]
fn plain_words_lead_to_settings() {
    let mut s = init();
    full(&mut s);
    for (text, name) in [
        ("corn", "Corners"),
        ("wallpaper", "Screen background"),
        ("autostart", "Start at sign-in"),
        ("dark mode", "Window colors"),
        ("brightness", "Dim when away"),
        ("screensaver", "Screensaver"),
        ("firefly", "Cat nap"),
        ("mouse", "Keep the mouse away"),
        ("overlay", "Show widgets on this display"),
        ("hotkey", "Next screen"),
        ("reset", "Keyboard shortcuts"),
        ("rename screen", "Rename screen"),
        ("discord", "Discord"),
        ("home assistant", "Add connection"),
        ("restore", "Backup"),
        ("neptune", "Neptune"),
        ("own style font", "Widget font"),
        ("nightly", "Updates"),
        ("new version", "Updates"),
        ("graphics card", "About"),
        ("bug", "About"),
    ] {
        let names: Vec<_> = found(&s, text).into_iter().map(|e| e.name).collect();
        assert!(names.iter().any(|n| n == name), "{text}: {names:?}");
        // A word brings a few settings, not half of them.
        assert!(names.len() < 12, "{text}: {names:?}");
    }
}

#[test]
fn every_result_opens_its_page_with_the_setting_in_view() {
    everywhere(results_open)
}

/// Two settings with the same name in one place would lead to the first of them.
#[test]
fn every_setting_has_a_place_of_its_own() {
    everywhere(|| {
        let mut s = init();
        full(&mut s);
        let mut places = std::collections::HashSet::new();
        for e in entries(&s) {
            let place = format!("{} {} {}", e.place.page, e.place.above, e.place.key);
            let first = places.insert(place.clone());
            assert!(first, "{} in {}: {place}", e.name, language::current())
        }
    })
}

#[test]
fn the_language_changes_at_once() {
    let mut rt = preferences();
    // The words of both languages lead to it, for those who picked the wrong one.
    for (from, to) in [("sprog", "da-DK"), ("language", "en-US")] {
        seek(&mut rt, from);
        testing::reach(&mut rt, "found-0");
        settle(&mut rt);
        rt.update(move |s, _| languages::change(s, to));
        settle(&mut rt);
        assert!(
            rt.find(&format!("setting-{}", t!("prefs-language")))
                .is_some(),
            "{to}"
        );
    }
    language::choose("da-DK");
    let names = |text| {
        found(&init(), text)
            .into_iter()
            .map(|e| e.name)
            .collect::<Vec<_>>()
    };
    for (text, name) in [("hjørner", "prefs-corners"), ("tapet", "media-background")] {
        assert!(
            names(text).iter().any(|n| n == language::text(name)),
            "{text}: {:?}",
            names(text)
        )
    }
}

fn results_open() {
    let mut rt = preferences();
    let all = entries(&rt.state);
    assert!(all.len() > 50);
    for e in all {
        seek(&mut rt, &e.name);
        let hits = found(&rt.state, &e.name);
        let i = hits.iter().position(|hit| hit.place == e.place).unwrap();
        testing::reach(&mut rt, &format!("found-{i}"));
        settle(&mut rt);
        assert_eq!(rt.state.panel, e.place.page, "{}", e.name);
        assert!(!rt.state.finder.on(rt.state.panel));
        if e.place.key.is_empty() {
            continue;
        }
        let path = format!("{}/{}", e.place.above, e.place.key);
        let (part, _) = rt.presented(&path).unwrap_or_else(|| panic!("{path}"));
        let (room, _) = rt.presented("prefs-page-room").unwrap();
        // What fits is there as a whole, and of the rest at least a part.
        let above = room[1] - part[1];
        let below = part[1] + part[3] - room[1] - room[3];
        let whole = above < 1. && below < 1.;
        let partly = above < part[3] && below < part[3];
        assert!(
            whole || part[3] > room[3] && partly,
            "{path} at {part:?} in {room:?}"
        );
    }
}

#[test]
fn the_search_waits_until_it_is_wanted() {
    let mut rt = window(init());
    rt.update(|s, _| prefs::open(s));
    settle(&mut rt);
    let focused = |rt: &Runtime<Deck>| {
        let all = rt.elements().into_iter().find(|e| e.focused);
        all.and_then(|e| e.key)
    };
    assert_eq!(focused(&rt).as_deref(), Some("prefs-general"));
}

#[test]
fn the_keyboard_is_enough() {
    let mut rt = preferences();
    seek(&mut rt, "color");
    let count = found(&rt.state, "color").len();
    assert!(count > 2);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.finder.index, 1);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.finder.index, count - 1);
    // Escape ends the search first, and closes the window after that.
    press(&mut rt, Key::Escape);
    assert!(rt.find("found-0").is_none() && rt.find("start-login").is_some());
    seek(&mut rt, "corners");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.panel, 1);
    let focused = rt.elements().into_iter().find(|e| e.focused).unwrap();
    assert_eq!(focused.key.as_deref(), Some("setting-Corners"));
    press(&mut rt, Key::Escape);
    assert!(!prefs::is_open(&rt.state));
}

#[test]
fn nothing_found_says_so_and_clearing_goes_back() {
    let mut rt = preferences();
    let text = |rt: &Runtime<Deck>| {
        let all = rt.elements().into_iter().filter(|e| !e.exiting);
        all.filter_map(|e| e.text).collect::<Vec<_>>().join("\n")
    };
    seek(&mut rt, "zebra");
    assert!(text(&rt).contains("No setting matches “zebra”."));
    testing::tap(&mut rt, "prefs-search-clear");
    settle(&mut rt);
    assert!(!text(&rt).contains("zebra") && rt.find("start-login").is_some());
    // A page on the left ends the search as well.
    seek(&mut rt, "zebra");
    testing::tap(&mut rt, "prefs-backup");
    settle(&mut rt);
    assert!(rt.state.panel == BACKUP && !text(&rt).contains("zebra"));
}

#[test]
fn everything_to_touch_has_room() {
    let mut rt = preferences();
    let high = |rt: &Runtime<Deck>, key: &str| rt.presented(key).unwrap().0[3];
    assert!(high(&rt, "prefs-search-room") >= 68.);
    // The room around the field belongs to it.
    let ([x, y, w, _], _) = rt.presented("prefs-search-room").unwrap();
    rt.pointer_down(x + w / 2., y + 4.);
    rt.pointer_up(x + w / 2., y + 4.);
    settle(&mut rt);
    press(&mut rt, Key::Text("s".into()));
    assert_eq!(rt.state.finder.text(PREFS), "s");
    assert!(high(&rt, "found-0") >= 68.);
}
