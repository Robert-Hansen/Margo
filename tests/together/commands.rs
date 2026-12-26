use crate::*;
use rune::Key;

#[test]
fn palette_keyboard() {
    let mut rt = rune::Runtime::new(init(), view, (890., 640.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.frame(0.);
    let mut key = |key| {
        let mut ev = rune::KeyEvent {
            key,
            mods: Default::default(),
        };
        ev.mods.cmd = matches!(ev.key, Key::Command(_));
        let arrow = matches!(ev.key, Key::Up | Key::Down);
        rt.key(ev);
        for _ in 0..4 {
            rt.frame(0.06);
        }
        if arrow {
            let i = rt.state.commands.index;
            let (_, y) = rt
                .find(&format!("result-{i}"))
                .expect("selected command must stay visible");
            // The window is drawn a little smaller, so there is more room around the palette.
            let more = (640. / rt.state.zoom.get() - 640.) / 2.;
            assert!(
                (186.0..505.0).contains(&(y - more)),
                "result {i} is outside palette at {y}"
            );
        }
        (
            rt.state.panel,
            rt.state.commands.open(),
            rt.state.commands.index,
        )
    };
    assert!(key(Key::Command('k')).1);
    for i in 1..=15 {
        assert_eq!(key(Key::Down).2, i);
    }
    for i in (0..15).rev() {
        assert_eq!(key(Key::Up).2, i);
    }
    assert_eq!(key(Key::Down).2, 1);
    assert_eq!(key(Key::Text("own styyle".into())).2, 0);
    assert_eq!(key(Key::Enter).0, 1);
    assert_eq!(key(Key::Command('/')).0, SHORTCUTS);
    assert!(key(Key::Command('k')).1);
    assert_eq!(key(Key::Text("#".into())).2, 0);
    assert_eq!(key(Key::Up).2, 2);
    assert_eq!(key(Key::Down).2, 0);
    assert_eq!(key(Key::Down).2, 1);
    assert_eq!(key(Key::Enter).0, 3)
}

#[test]
fn a_shortcut_changes_in_its_popup() {
    let mut s = init();
    commands::open(&mut s);
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    let settle = |rt: &mut rune::Runtime<Deck>| {
        for _ in 0..20 {
            rt.frame(0.03);
        }
    };
    let press = |rt: &mut rune::Runtime<Deck>, key: Key| {
        let mut ev = rune::KeyEvent {
            key,
            mods: Default::default(),
        };
        ev.mods.cmd = matches!(ev.key, Key::Command(_));
        rt.key(ev);
        settle(rt)
    };
    let shows = |rt: &rune::Runtime<Deck>, text: &str| {
        let mut all = rt.elements().into_iter().filter(|e| !e.exiting);
        all.any(|e| e.text.is_some_and(|t| t == text))
    };
    settle(&mut rt);
    press(&mut rt, Key::Command('/'));
    assert_eq!(rt.state.panel, SHORTCUTS);
    // Create screen.
    testing::tap(&mut rt, "keys-action-2");
    settle(&mut rt);
    assert!(rt.find("shortcut-save").is_none());
    press(&mut rt, Key::Command('d'));
    assert!(shows(&rt, "Already bound to “Go to displays”"));
    assert_eq!(rt.state.panel, SHORTCUTS, "the keys must not act");
    press(&mut rt, Key::Command('j'));
    assert!(shows(&rt, "Free to use"));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.commands.binding(2), (2, 74));
    assert!(rt.find("shortcut-keys").is_none());
    // An action without keys is one press further away.
    testing::reach(&mut rt, "shortcuts-more");
    settle(&mut rt);
    testing::reach(&mut rt, "keys-action-10");
    settle(&mut rt);
    press(&mut rt, Key::Command('j'));
    testing::tap(&mut rt, "shortcut-save");
    settle(&mut rt);
    assert_eq!(rt.state.commands.binding(10), (2, 74));
    assert_eq!(rt.state.commands.binding(2), (0, 0));
    testing::reach(&mut rt, "keys-action-10");
    settle(&mut rt);
    testing::tap(&mut rt, "shortcut-remove");
    settle(&mut rt);
    assert_eq!(rt.state.commands.binding(10), (0, 0));
    // The search looks in all tabs. Escape empties it first.
    testing::reach(&mut rt, "shortcuts-search");
    settle(&mut rt);
    for letter in ["s", "c", "e", "n", "e"] {
        press(&mut rt, Key::Text(letter.into()))
    }
    assert_eq!(rt.state.commands.search.text, "scene");
    assert!(rt.find("keys-action-0").is_none());
    press(&mut rt, Key::Escape);
    assert!(rt.state.commands.search.text.is_empty() && rt.state.panel == SHORTCUTS);
    rt.update(|s, _| s.commands.search = rune::TextEdit::new("previous screen"));
    settle(&mut rt);
    assert!(rt.find("keys-action-20").is_some() && rt.find("keys-global-1").is_some());
    testing::reach(&mut rt, "keys-global-1");
    settle(&mut rt);
    assert!(rt.find("shortcut-keys").is_some());
    press(&mut rt, Key::Escape);
    rt.update(|s, _| s.commands.search = Default::default());
    settle(&mut rt);
    // Escape closes the popup first, then Preferences.
    testing::reach(&mut rt, "keys-action-0");
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    assert!(rt.state.commands.edit.is_none() && rt.state.panel == SHORTCUTS);
    press(&mut rt, Key::Escape);
    assert!(!prefs::is_open(&rt.state))
}
