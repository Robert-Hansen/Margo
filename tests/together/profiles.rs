use crate::*;
use margo_app::profiles::*;

#[test]
fn cancel_then_delete_in_dialog() {
    let mut s = init();
    delete_scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    for key in ["cancel-delete-profile", "confirm-delete-profile"] {
        for _ in 0..18 {
            rt.frame(0.016);
        }
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        if key == "cancel-delete-profile" {
            assert_eq!(rt.state.profiles.book.profiles.len(), 3);
            assert!(rt.state.profiles.delete_id.is_none());
            request_delete(&mut rt.state);
            rt.invalidate()
        }
    }
    let m = &rt.state.profiles;
    assert_eq!(m.current, 0);
    assert_eq!(m.book.manual, None);
    assert_eq!(m.book.profiles.len(), 2);
    assert_eq!(m.book.rules.len(), 1);
    assert_eq!(m.book.rules[0].target, 1);
    assert_eq!(m.book.profiles[1].name, "Development")
}

#[test]
fn keyboard_priority_follows_the_moved_rule() {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.frame(0.);
    let (x, y) = rt.find("rule-grip-2").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    for (key, first) in [(rune::Key::Down, 2), (rune::Key::Up, 1)] {
        rt.key(rune::KeyEvent {
            key,
            mods: Default::default(),
        });
        rt.frame(0.016);
        assert_eq!(rt.state.profiles.book.rules[0].target, first);
    }
}

#[test]
fn reorder_in_window() {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("rule-grip-2").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x, y + automation::ROW + 10.);
    rt.frame(0.016);
    rt.pointer_up(x, y + automation::ROW + 10.);
    rt.frame(0.016);
    assert_eq!(rt.state.profiles.book.rules[0].target, 2)
}

#[test]
fn sidebar_opens_profiles_and_editor() {
    let mut rt = rune::Runtime::new(init(), view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    for key in ["preferences", "prefs-automation", "new-rule"] {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..30 {
            rt.frame(0.016);
        }
    }
    assert_eq!(rt.state.panel, PROFILES);
    assert!(rt.state.profiles.building)
}

#[test]
fn condition_controls_in_compact_window() {
    let mut s = init();
    scene(&mut s);
    s.profiles.edit_rule(1);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    for _ in 0..30 {
        rt.frame(0.016);
    }
    for key in ["add-condition", "condition-0", "remove-condition"] {
        rt.update(move |_, tx| tx.scroll_into_view(key));
        for _ in 0..30 {
            rt.frame(0.016);
        }
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..30 {
            rt.frame(0.016);
        }
        match key {
            "add-condition" => {
                assert_eq!(rt.state.profiles.kind, Trigger::FocusedTitle as usize)
            }
            "condition-0" => assert_eq!(rt.state.profiles.pattern.text, "Code.exe"),
            _ => assert!(rt.state.profiles.other_conditions.is_empty()),
        }
    }
}
