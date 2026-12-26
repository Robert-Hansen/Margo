use crate::*;
use margo_app::ytm::*;

fn player() -> Deck {
    let mut s = init();
    scene(&mut s);
    s
}

#[test]
fn swiping_the_player_bar_opens_and_closes_now_playing() {
    let mut s = player();
    s.ytm.account = true;
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    // Moves in ten steps and returns how far Now Playing was open before letting go.
    let swipe = |rt: &mut rune::Runtime<Deck>, key: &str, x: f32, y: f32| {
        let (a, b) = rt.find(key).unwrap();
        rt.pointer_down(a, b);
        for n in 1..=10 {
            let f = n as f32 / 10.;
            rt.pointer_move(a + x * f, b + y * f);
            rt.frame(0.016);
        }
        let pulled = rt.state.ytm.pulled;
        rt.pointer_up(a + x, b + y);
        rt.frame(0.016);
        pulled
    };
    assert!(swipe(&mut rt, "ytm-expand", 0., -300.).is_some_and(|f| f > 0.4));
    assert!(rt.state.ytm.expanded && rt.state.ytm.pulled.is_none());
    // Starting on a button works too, and does not press it.
    rt.state.ytm.expanded = false;
    rt.state.ytm.transition = None;
    rt.frame(0.016);
    swipe(&mut rt, "ytm-heart", 0., -300.);
    assert!(rt.state.ytm.expanded);
    assert!(rt.state.ytm.ratings.get("0").is_none_or(|r| !r.pending));
    // Down again.
    rt.state.ytm.transition = None;
    swipe(&mut rt, "ytm-expand", 0., 60.);
    assert!(!rt.state.ytm.expanded);
    rt.state.ytm.transition = None;
    // Sideways does not pull it.
    assert_eq!(swipe(&mut rt, "ytm-heart", 300., 0.), None);
    assert!(!rt.state.ytm.expanded);
    testing::tap(&mut rt, "ytm-expand");
    assert!(rt.state.ytm.expanded);
}

#[test]
fn equalizer_sliders_and_presets() {
    let mut s = init();
    equalizer_scene(&mut s);
    s.ytm.prefs.eq = [0; 10];
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("ytm-eq-2").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x, y - 60.);
    rt.pointer_move(x, y - 400.);
    rt.pointer_up(x, y - 400.);
    rt.frame(0.016);
    assert_eq!(rt.state.ytm.prefs.eq, [0, 0, 12, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(rt.state.ytm.preset(), None);
    testing::tap(&mut rt, "ytm-eq-preset");
    testing::tap(&mut rt, "ytm-pick-1");
    assert_eq!(rt.state.ytm.preset(), Some(1));
    assert!(rt.state.ytm.picker.is_none());
}

#[test]
fn stats_are_erased_only_after_asking() {
    let mut s = init();
    stats_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-stats-erase");
    testing::tap(&mut rt, "ytm-erase-cancel");
    assert!(!rt.state.ytm.stats.is_empty());
    testing::tap(&mut rt, "ytm-stats-erase");
    testing::tap(&mut rt, "ytm-erase-button");
    assert!(rt.state.ytm.stats.is_empty() && rt.state.ytm.picker.is_none());
}
