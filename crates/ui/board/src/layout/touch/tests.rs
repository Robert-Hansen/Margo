use super::*;
use rune::{Runtime, TouchPhase::*};

type Rt = Runtime<Deck>;

fn overlay(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    if active(s) {
        super::view(s, w, h)
    } else {
        el().size(w, h).child(dashboard::draw(s, w, h, false))
    }
}

fn runtime() -> Rt {
    let mut s = init();
    s.layouts[0] = vec![
        rect(kinds::CLOCK_FACE, 0, 0, 12, 6),
        rect(kinds::NETWORK, 24, 0, 6, 6),
    ];
    let mut rt = Runtime::new(s, overlay, (1920., 540.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn settle(rt: &mut Rt) {
    for _ in 0..24 {
        rt.frame(0.016);
    }
}

fn tap(rt: &mut Rt, key: &str, t: f64) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
    rt.touch(2, Started, x, y, t);
    rt.touch(2, Ended, x, y, t + 0.07);
    settle(rt)
}

#[test]
fn hold_move_resize_remove_and_undo() {
    let mut rt = runtime();
    let base = rt.state.layouts.clone();
    rt.touch(1, Started, 150., 120., 0.);
    rt.frame(0.54);
    assert!(active(&rt.state), "hold did not start");
    rt.touch(1, Moved, 350., 120., 0.6);
    rt.frame(0.016);
    assert!(rt.find("snap-grid").is_some(), "lost drag");
    rt.touch(1, Ended, 350., 120., 0.7);
    settle(&mut rt);
    assert_eq!(rt.state.layouts[0][0].x, 5);
    let mut incoming = base.clone();
    let names = rt.state.names.clone();
    let profile = rt.state.profile;
    reconcile(&mut rt.state, profile, 0, &names, &mut incoming);
    rt.state.layouts = incoming;
    assert_eq!(rt.state.layouts[0][0].x, 5);
    let (x, y) = rt.find("touch-resize-0-1").unwrap();
    rt.touch(2, Started, x, y, 1.);
    rt.touch(2, Moved, x + 94., y + 35., 1.1);
    rt.frame(0.016);
    rt.touch(2, Ended, x + 94., y + 35., 1.2);
    settle(&mut rt);
    let r = rt.state.layouts[0][0];
    assert_eq!((r.w, r.h), (15, 7));
    assert!(rt.find("touch-resize-1-1").is_none());
    tap(&mut rt, "touch-move-1", 1.6);
    assert!(rt.find("touch-resize-1-1").is_some());
    tap(&mut rt, "touch-remove", 2.);
    assert_eq!(rt.state.layouts[0].len(), 1);
    tap(&mut rt, "touch-undo", 3.);
    assert_eq!(rt.state.layouts[0].len(), 2);
    tap(&mut rt, "touch-done", 4.);
    assert!(!active(&rt.state));
    assert_eq!(rt.state.layouts[0][0], r);
    undo(&mut rt.state);
    assert_eq!(rt.state.layouts, base);
}

#[test]
fn quick_swipe_and_viewer_do_not_enter_edit_mode() {
    let mut rt = runtime();
    rt.touch(1, Started, 380., 140., 0.);
    rt.touch(1, Moved, -80., 140., 0.09);
    rt.touch(1, Ended, -100., 140., 0.11);
    settle(&mut rt);
    assert!(!active(&rt.state));
    assert_eq!(rt.state.page, 1);
    let mut rt = runtime();
    rt.state.access.viewer = true;
    rt.invalidate();
    rt.frame(0.);
    rt.touch(2, Started, 200., 120., 1.);
    rt.frame(0.55);
    rt.touch(2, Ended, 200., 120., 1.6);
    settle(&mut rt);
    assert!(!active(&rt.state));
}

#[test]
fn drag_after_lifting_cannot_swipe_or_overwrite_a_controller_change() {
    let mut rt = runtime();
    let mut newer = rt.state.layouts.clone();
    rt.touch(1, Started, 200., 100., 0.);
    rt.frame(0.55);
    rt.touch(1, Ended, 200., 100., 0.6);
    settle(&mut rt);
    rt.touch(2, Started, 200., 100., 1.);
    rt.touch(2, Moved, 451., 100., 1.07);
    rt.touch(2, Ended, 451., 100., 1.1);
    settle(&mut rt);
    assert_eq!(rt.state.page, 0);
    assert_eq!(rt.state.layouts[0][0].x, 8);
    newer[0][0].x = 3;
    let names = rt.state.names.clone();
    let profile = rt.state.profile;
    reconcile(&mut rt.state, profile, 0, &names, &mut newer);
    assert!(!active(&rt.state));
    assert_eq!(newer[0][0].x, 3);
}

#[test]
fn hold_suppresses_folder_action_and_cancel_restores() {
    let mut rt = runtime();
    layout::folder_scene(&mut rt.state);
    rt.invalidate();
    settle(&mut rt);
    let before = rt.state.layouts.clone();
    let (x, y) = rt.find(&format!("folder-{}", before[0][0].id)).unwrap();
    rt.touch(1, Started, x, y, 1.);
    rt.frame(0.52);
    rt.touch(1, Ended, x, y, 1.6);
    settle(&mut rt);
    assert!(active(&rt.state));
    assert!(rt.state.folder.open.is_none());
    tap(&mut rt, "touch-remove", 2.);
    tap(&mut rt, "touch-cancel", 3.);
    assert_eq!(rt.state.layouts, before);
    assert!(!active(&rt.state));
}

#[test]
fn the_display_adds_and_replaces_widgets() {
    let mut rt = runtime();
    begin(&mut rt.state);
    rt.invalidate();
    settle(&mut rt);
    tap(&mut rt, "touch-add", 1.);
    let clock = format!("touch-kind-{}", kinds::CLOCK_FACE);
    tap(&mut rt, &clock, 2.);
    assert_eq!(rt.state.layouts[0].len(), 3);
    assert_eq!(rt.state.edit.selected, 2);
    tap(&mut rt, "touch-swap", 3.);
    assert!(rt.find(&clock).is_none(), "the same one again");
    tap(&mut rt, "touch-back", 4.);
    tap(&mut rt, "touch-swap", 5.);
    let weather = format!("touch-kind-{}", kinds::WEATHER);
    tap(&mut rt, &weather, 6.);
    assert_eq!(rt.state.layouts[0][2].kind, kinds::WEATHER);
    tap(&mut rt, "touch-undo", 7.);
    assert_eq!(rt.state.layouts[0][2].kind, kinds::CLOCK_FACE);
    tap(&mut rt, "touch-done", 8.);
    assert!(!active(&rt.state));
    assert_eq!(rt.state.layouts[0].len(), 3);
}
