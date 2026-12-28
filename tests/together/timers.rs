use crate::*;
use margo_app::timers::*;

#[test]
fn ringing_shows_on_every_screen_until_a_tap() {
    let mut s = init();
    ringing_scene(&mut s);
    s.page = 1;
    s.strip.dim = true;
    strip::watch(&mut s);
    assert!(!s.strip.dim);
    let id = widgets(&s).next().unwrap();
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.state.needs.settle();
    testing::tap(&mut rt, "timer-stop");
    assert!(!ringing(&rt.state));
    let all = read(&rt.state, id);
    assert!(all[0].until.is_none() && all[1].left.is_some());
    // Nobody was there for a while.
    change(&mut rt.state, id, 0, |t| t.until = Some(stamp() - RING - 5));
    tick(&mut rt.state);
    assert!(read(&rt.state, id)[0].until.is_none());
}

#[test]
fn timers_are_edited_and_large_enough() {
    let mut s = init();
    settings_scene(&mut s);
    let id = widgets(&s).next().unwrap();
    let mut rt = rune::Runtime::new(s, view, (1200., 900.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "timer-pick-1");
    testing::tap(&mut rt, "timer-step-3");
    assert_eq!(read(&rt.state, id)[1].seconds, 1500);
    testing::tap(&mut rt, "timer-remove");
    assert_eq!(read(&rt.state, id).len(), 3);
    testing::tap(&mut rt, "timer-add");
    assert_eq!(read(&rt.state, id)[3].name, "Timer");
    for (w, h) in [(6, 4), (12, 6), (24, 4)] {
        let mut s = init();
        s.layouts[0] = vec![layout::sized(KIND, w, h)];
        let id = s.layouts[0][0].id;
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        testing::tap(&mut rt, &format!("timer-{id}-0"));
        for key in [format!("timer-{id}-0"), format!("timer-more-{id}-0")] {
            let ([_, _, bw, bh], _) = rt.presented(&key).unwrap();
            assert!(bw >= 48. && bh >= 60., "{key} {bw}x{bh} at {w}x{h}");
        }
    }
}
