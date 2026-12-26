use crate::*;
use margo_app::startup::*;
use rune::LoginItemStatus as Login;

#[test]
fn quick_switch_checks_stable_ids_and_viewer() {
    let mut s = init();
    profiles::scene(&mut s);
    s.panel = 0;
    let old = menu(&s);
    assert!(choose(&mut s, "screen:0:1"));
    assert_eq!(s.page, 1);
    assert_ne!(old, menu(&s));
    assert!(choose(&mut s, "profile:1"));
    assert_eq!(s.profile, 1);
    assert!(!choose(&mut s, "screen:0:1"));
    assert!(choose(&mut s, "automatic"));
    assert!(!s.active);
    assert_eq!(s.panel, 0);
    s.access.viewer = true;
    assert!(!choose(&mut s, "profile:2"));
    assert!(choose(&mut s, "screen:1:2"));
    assert_eq!(s.page, 2);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("toggle").is_none());
    assert!(rt.find("add-screen").is_none())
}

#[test]
fn tray_toggle_is_independent_and_requires_a_working_tray_to_hide() {
    let mut s = init();
    s.panel = PREFS;
    s.setup.startup.login = Some(Login::Disabled);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    for enabled in [true, false] {
        let (x, y) = rt.find("start-tray").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.setup.startup.minimized, enabled);
        assert!(!rt.state.setup.startup.hide_on_minimize());
        assert_eq!(rt.state.setup.startup.login, Some(Login::Disabled));
    }
}

#[test]
fn close_to_tray_is_independent_and_falls_back_when_unavailable() {
    let mut s = init();
    s.panel = PREFS;
    s.active = true;
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    for enabled in [true, false] {
        let (x, y) = rt.find("close-tray").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.setup.startup.close_to_tray, enabled);
        assert!(!rt.state.setup.startup.minimized);
        assert!(!rt.state.setup.startup.hide_on_close());
        assert!(rt.state.active)
    }
}
