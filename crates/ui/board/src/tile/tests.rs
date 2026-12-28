//! Touches widgets on a screen, as a finger would.
use super::*;
use testing::{hold, tap};

type Rt = rune::Runtime<Deck>;

fn overlay(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    el().size(w, h).child(dashboard::draw(s, w, h, false))
}

fn screen(widgets: &[(usize, u8)], [w, h]: [i32; 2]) -> (Rt, Vec<u64>) {
    let mut s = init();
    let place = |(i, (kind, mode)): (usize, &(usize, u8))| {
        let mut r = layout::placed(*kind, i as i32 * w, 0, w, h);
        r.mode = *mode;
        r
    };
    s.layouts[0] = widgets.iter().enumerate().map(place).collect();
    let ids = s.layouts[0].iter().map(|r| r.id).collect();
    let mut rt = Rt::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    (rt, ids)
}

#[test]
fn two_focus_timers_count_on_their_own() {
    let (mut rt, ids) = screen(&[(kinds::FOCUS, 0), (kinds::FOCUS, 1)], [12, 8]);
    let runs = |rt: &Rt| {
        let all = rt.state.sessions.0.lock().unwrap();
        ids.iter()
            .map(|id| all.get(id).is_some_and(|v| v.until.is_some()))
            .collect::<Vec<_>>()
    };
    tap(&mut rt, "timer1");
    assert_eq!(runs(&rt), [false, true]);
    tap(&mut rt, "timer0");
    tap(&mut rt, "timer1");
    assert_eq!(runs(&rt), [true, false]);
}

#[test]
fn a_count_is_only_reset_by_holding() {
    let (mut rt, ids) = screen(&[(kinds::COUNTER, 0), (kinds::SCOREBOARD, 0)], [12, 8]);
    let state = |rt: &Rt, i: usize| rt.state.sessions.0.lock().unwrap()[&ids[i]].clone();
    instruments::Sessions::set_number(&mut rt.state, ids[0], 7);
    tap(&mut rt, &format!("action-{}-home", ids[1]));
    let resets = [
        format!("counter-reset-{}", ids[0]),
        format!("action-{}-reset", ids[1]),
    ];
    for key in &resets {
        tap(&mut rt, key)
    }
    assert!(rt.state.sessions.hinted(ids[0]));
    assert_eq!((state(&rt, 0).number, state(&rt, 1).scores), (7, [1, 0]));
    for key in &resets {
        hold(&mut rt, key)
    }
    assert_eq!((state(&rt, 0).number, state(&rt, 1).scores), (0, [0, 0]));
}

#[test]
fn a_month_is_turned_on_both_sides() {
    let (mut rt, ids) = screen(&[(kinds::CALENDAR, 1)], [12, 10]);
    let months = |rt: &Rt| {
        let all = rt.state.sessions.0.lock().unwrap();
        all.get(&ids[0]).map_or(0, |v| v.months())
    };
    let [back, on] = [-1, 1].map(|step| format!("month-{step}-{}", ids[0]));
    tap(&mut rt, &on);
    tap(&mut rt, &on);
    assert_eq!(months(&rt), 2);
    tap(&mut rt, &back);
    assert_eq!(months(&rt), 1);
}

#[test]
fn a_timer_can_be_added_where_none_is() {
    let (mut rt, ids) = screen(&[(timers::KIND, 0)], [8, 6]);
    let id = ids[0];
    rt.update(move |s, _| s.work.set(id, "[]".into(), 0));
    rt.frame(0.016);
    tap(&mut rt, &format!("timer-new-{}", ids[0]));
    assert_eq!(timers::read(&rt.state, ids[0]).len(), 1);
}

#[test]
fn all_copies_and_timers_can_be_reached() {
    let (mut rt, ids) = screen(&[(clipboard::KIND, 0), (timers::KIND, 0)], [8, 6]);
    tap(&mut rt, &format!("clip-on-{}", ids[0]));
    for n in 0..12 {
        clipboard::STORE.lock().unwrap().add(format!("copy {n}"))
    }
    let all = vec![timers::Timer::new("Tea", 60); 7];
    let all = serde_json::to_string(&all).unwrap();
    rt.state.work.set(ids[1], all, 0);
    rt.frame(0.016);
    testing::reach(&mut rt, &format!("timer-new-{}", ids[1]));
    assert_eq!(timers::read(&rt.state, ids[1]).len(), 8);
    testing::reach(&mut rt, &format!("clip-{}-11", ids[0]));
    assert!(clipboard::STORE.lock().unwrap().note.is_some());
}
