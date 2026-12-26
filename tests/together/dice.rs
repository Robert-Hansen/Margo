use crate::*;

#[test]
fn rolling_is_local_to_one_die() {
    let mut s = init();
    layout::dice_scene(&mut s);
    let first = s.layouts[0][0].id;
    let second = s.layouts[0][1].id;
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, &format!("roll-{first}"));
    assert!(rt.state.rolls.progress(first) < 1.);
    assert_eq!(rt.state.rolls.progress(second), 1.);
    assert!((1..=4).contains(&rt.state.sessions.number(first)));
    assert_eq!(rt.state.sessions.number(second), 0);
}

fn board() -> (rune::Runtime<Deck>, Vec<u64>) {
    let mut s = init();
    layout::touch_scene(&mut s);
    let ids = s.layouts[0].iter().map(|r| r.id).collect();
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    (rt, ids)
}

#[test]
fn every_die_and_coin_answers_alone() {
    let (mut rt, ids) = board();
    for (i, id) in ids[..8].iter().enumerate() {
        let before: Vec<_> = ids.iter().map(|id| rt.state.sessions.number(*id)).collect();
        assert_eq!(before[i], 0);
        let what = if i < 4 { "roll" } else { "flip" };
        tap(&mut rt, &format!("{what}-{id}"));
        assert!(rt.state.sessions.number(*id) > 0);
        for (other, before) in ids.iter().zip(before).filter(|(other, _)| *other != id) {
            assert_eq!(rt.state.sessions.number(*other), before);
        }
    }
    let pair = rt.state.sessions.number(ids[3]);
    assert!((1..=6).contains(&(pair % 100)) && (1..=6).contains(&(pair / 100)));
}

#[test]
fn every_water_tracker_counts() {
    let (mut rt, ids) = board();
    let glasses = |rt: &rune::Runtime<Deck>, id: u64| {
        let all = rt.state.sessions.0.lock().unwrap();
        all.get(&id).map_or(0, |v| v.glasses)
    };
    for id in &ids[9..] {
        tap(&mut rt, &format!("action-{id}-glass"));
        tap(&mut rt, &format!("action-{id}-glass"));
        assert_eq!(glasses(&rt, *id), 2);
        assert!(rt.state.rolls.active());
        tap(&mut rt, &format!("action-{id}-less"));
        assert_eq!(glasses(&rt, *id), 1);
        tap(&mut rt, &format!("action-{id}-clear"));
        assert_eq!(glasses(&rt, *id), 0);
    }
    // Of many glasses, one fills all up to itself, and empties when it is the last.
    let id = ids[8];
    for (glass, expected) in [(4, 5), (1, 2), (1, 1), (0, 0)] {
        tap(&mut rt, &format!("action-{id}-glass-{glass}"));
        assert_eq!(glasses(&rt, id), expected);
    }
    tap(&mut rt, &format!("action-{id}-more"));
    assert_eq!(glasses(&rt, id), 1);
}

#[test]
fn static_shows_the_result_at_once() {
    let (mut rt, ids) = board();
    rt.state.chart_settings.still = true;
    tap(&mut rt, &format!("roll-{}", ids[0]));
    tap(&mut rt, &format!("action-{}-glass", ids[9]));
    assert!(rt.state.sessions.number(ids[0]) > 0);
    assert!(!rt.state.rolls.active());
}

#[test]
fn only_dice_with_numbers_have_a_kind() {
    for (i, shown) in [(0, true), (1, false), (2, true), (3, true)] {
        let mut s = init();
        layout::touch_scene(&mut s);
        layout::select(&mut s, i);
        let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
        rt.frame(0.);
        assert_eq!(rt.find("die-type-trigger").is_some(), shown);
    }
}

#[test]
fn a_drink_is_chosen_and_keeps_the_goal_and_the_reset() {
    let mut s = init();
    layout::touch_scene(&mut s);
    layout::select(&mut s, 11);
    s.layouts[0][11].mode = drinks::mode(2, true, drinks::WATER);
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    // The three drinks share one control.
    for (side, drink) in [
        (90., drinks::WINE),
        (0., drinks::SODA),
        (-90., drinks::WATER),
    ] {
        let (x, y) = rt.find("drink").unwrap();
        rt.pointer_down(x + side, y);
        rt.pointer_up(x + side, y);
        rt.frame(0.016);
        assert_eq!(rt.state.layouts[0][11].mode, drinks::mode(2, true, drink));
    }
}
