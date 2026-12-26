use super::*;
use rune::{Color, Cx, Env, Runtime, TouchPhase::*};

const SIZES: [(f32, f32); 7] = [
    (2560., 720.),
    (1920., 480.),
    (1280., 400.),
    (1024., 600.),
    (800., 480.),
    (1920., 1080.),
    (720., 2560.),
];

fn view(s: &Deck, cx: &mut Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    el().size(w, h)
        .fill(Color::BLACK)
        .children(edge(s, w, h))
        .children(draw(s, w, h))
}

fn window(s: Deck, size: (f32, f32)) -> Runtime<Deck> {
    let mut rt = Runtime::new(s, view, size, Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn sound() -> Vec<telemetry::Channel> {
    let one = |id: &str| telemetry::Channel {
        id: id.into(),
        level: 0.5,
        ..Default::default()
    };
    vec![one("Output:1"), one("Input:1")]
}

fn settled(rt: &mut Runtime<Deck>) {
    for _ in 0..40 {
        rt.frame(0.016);
    }
}

fn pull(rt: &mut Runtime<Deck>, x: f32, y: f32) {
    rt.touch(1, Started, 1200., 6., 0.);
    for i in 1..=5 {
        let t = i as f32 / 5.;
        rt.touch(1, Moved, 1200. + x * t, 6. + y * t, 0.2 * f64::from(t));
        rt.frame(0.016);
    }
    // It rests, so that it is no flick.
    rt.touch(1, Moved, 1200. + x, 6. + y, 0.6);
    rt.touch(1, Ended, 1200. + x, 6. + y, 0.8);
    settled(rt)
}

#[test]
fn it_is_pulled_down_and_pushed_up() {
    let mut rt = window(init(), (2560., 720.));
    assert!(rt.find("quick-panel").is_none());
    pull(&mut rt, 0., 60.);
    assert!(!rt.state.quick.open, "a small pull is not enough");
    pull(&mut rt, 0., 400.);
    assert!(rt.state.quick.open);
    let (x, y) = rt.find("quick-handle").unwrap();
    assert!(y < 720.);
    rt.touch(2, Started, x, y, 1.);
    rt.touch(2, Moved, x, y - 300., 1.1);
    rt.touch(2, Ended, x, y - 300., 1.2);
    settled(&mut rt);
    assert!(!rt.state.quick.open && rt.find("quick-panel").is_none());
}

#[test]
fn sideways_the_edge_still_changes_the_screen() {
    let s = init();
    s.swipe.width.set(2560.);
    let mut rt = window(s, (2560., 720.));
    pull(&mut rt, -900., 10.);
    assert!(!rt.state.quick.open);
    assert_eq!(rt.state.page, 1);
}

#[test]
fn a_screen_opens_and_the_panel_goes() {
    let mut s = init();
    scene(&mut s);
    let mut rt = window(s, (2560., 720.));
    let (x, y) = rt.find("quick-screen-1").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settled(&mut rt);
    assert_eq!(rt.state.page, 1);
    assert!(!rt.state.quick.open);
}

#[test]
fn everything_fits_every_display() {
    for size in SIZES {
        let mut s = init();
        scene(&mut s);
        s.data.channels = sound();
        let v = shape(size.0, size.1);
        let rt = window(s, size);
        let left = (size.0 - v.w) / 2.;
        for key in [
            "quick-screen-0",
            "quick-mute",
            "quick-mic",
            "quick-edit",
            "quick-dim",
            "quick-desktop",
            "quick-handle",
        ] {
            let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} {size:?}"));
            assert!(x > left && x < left + v.w, "{key} {size:?}");
            assert!(y > 0. && y < v.h && v.h < size.1, "{key} {size:?}");
        }
        // The buttons end above the handle.
        let button = rt.find("quick-edit").unwrap().1 + 42. * v.u;
        let handle = rt.find("quick-handle").unwrap().1 - 17. * v.u;
        assert!(button <= handle + 1., "{size:?}: {button} {handle}");
    }
}
