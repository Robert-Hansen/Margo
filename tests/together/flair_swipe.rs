use crate::*;
use margo_app::flair::swipe::settle;
use margo_app::flair::swipe::*;
use rune::TouchPhase::{Ended, Moved, Started};

type Screen = rune::Runtime<Deck>;

fn wait(rt: &mut Screen) {
    for _ in 0..40 {
        rt.frame(0.016);
    }
}

/// A finger that lands on `key` and goes `far` to the side.
fn finger(rt: &mut Screen, key: &str, far: f32) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
    rt.touch(1, Started, x, y, 0.);
    rt.frame(0.016);
    for i in 1..=8 {
        let part = i as f32 / 8.;
        rt.touch(1, Moved, x + far * part, y, 0.03 * i as f64);
        rt.frame(0.016);
    }
    rt.touch(1, Ended, x + far, y, 0.5);
    wait(rt)
}

fn fold(rt: &mut Screen, key: &str) {
    testing::tap(rt, &format!("{key}-delete"));
    std::thread::sleep(FOLD + Duration::from_millis(20));
    rt.update(|s, tx| {
        settle(s, tx);
    });
    wait(rt)
}

fn screen(s: Deck) -> Screen {
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

#[test]
fn a_timer_is_swiped_away_and_the_other_way_changes_the_screen() {
    let mut s = init();
    timers::scene(&mut s);
    let item = *s.layouts[0]
        .iter()
        .find(|r| r.kind == timers::KIND)
        .unwrap();
    let id = item.id;
    let left = move |rt: &Screen| timers::timer_names(&rt.state, id);
    let mut rt = screen(s);
    let all = left(&rt);
    let (row, more) = (format!("timer-{id}-0"), format!("timer-more-{id}-0"));
    // It may start on a button of the row, which then does nothing.
    finger(&mut rt, &more, -160.);
    assert_eq!(rt.state.page, 0);
    assert!(with(&row, |r| r.open));
    // A tap on the row only closes it.
    testing::tap(&mut rt, &more.replace("more", "reset"));
    finger(&mut rt, &row, 160.);
    assert!(!with(&row, |r| r.open) && rt.state.page == 0);
    finger(&mut rt, &row, -160.);
    fold(&mut rt, &row);
    assert_eq!(left(&rt), all[1..]);
    finger(&mut rt, &row, 900.);
    assert_eq!(rt.state.page, rt.state.layouts.len() - 1);
}

#[test]
fn a_song_is_swiped_out_of_the_queue() {
    let mut s = init();
    ytm::expanded_scene(&mut s);
    let mut rt = screen(s);
    let next = ytm::queued(&rt.state);
    let key = "ytm-next-1";
    finger(&mut rt, key, -300.);
    fold(&mut rt, key);
    let now = ytm::queued(&rt.state);
    assert!(now[0] == next[0] && now[1..] == next[2..], "{now:?}");
    // A tap still plays.
    testing::tap(&mut rt, key);
    assert_eq!(ytm::playing(&rt.state), 1);
}
