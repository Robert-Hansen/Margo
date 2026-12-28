use super::*;
use crate::ask::Met;
use crate::story::tests::{now, rain};

fn copenhagen() -> Place {
    ("Copenhagen".into(), 55.7, 12.6)
}

fn answer(said: Said, wide: Option<Wide>) -> Answer {
    Answer {
        place: copenhagen(),
        met: Some(Met {
            said,
            wait: 300,
            changed: Some("today".into()),
        }),
        wide: Some(wide),
    }
}

/// Dry for so many steps of five minutes, then rain.
fn soon(steps: usize) -> Rain {
    let mut all = [0.; 24];
    all[steps..].fill(1.);
    rain(&all)
}

fn with(rain: Rain) -> State {
    let mut s = State {
        loaded: true,
        ..State::default()
    };
    assert!(s.plan(Some(copenhagen()), true, now()).is_some());
    s.take(answer(Said::Rain(rain), None), now());
    s
}

fn wide() -> Wide {
    let rain = Rain {
        source: Source::OpenMeteo,
        ..soon(10)
    };
    Wide {
        rain,
        hours: vec![],
    }
}

/// When the reminder comes.
fn at(s: &State) -> Option<i64> {
    s.reminder().expect("a reminder").at()
}

#[test]
fn nobody_is_asked_without_a_reason() {
    let mut s = State::default();
    assert!(s.plan(None, true, now()).is_none());
    assert!(s.plan(Some(copenhagen()), false, now()).is_none());
    let first = s.plan(Some(copenhagen()), true, now()).unwrap();
    assert!(first.met == Some(None) && first.wide);
    // One question at a time.
    assert!(s.waits(now()));
    assert!(s.plan(Some(copenhagen()), true, now()).is_none());
    s.take(answer(Said::Rain(soon(5)), Some(wide())), now());
    assert!(!s.waits(now()));
    assert!(s.plan(Some(copenhagen()), true, now() + 299).is_none());
    let next = s.plan(Some(copenhagen()), true, now() + 300).unwrap();
    assert!(next.met == Some(Some("today".into())) && !next.wide);
}

#[test]
fn a_reminder_asks_while_nobody_sees_the_widget() {
    let mut s = with(rain(&[0.; 24]));
    assert!(s.plan(Some(copenhagen()), false, now() + 900).is_none());
    s.toggle(now());
    assert!(s.plan(Some(copenhagen()), false, now() + 899).is_none());
    let ask = s.plan(Some(copenhagen()), false, now() + 900).unwrap();
    assert!(ask.met.is_some() && !ask.wide);
    // Rain that is near is looked at more often.
    let mut s = with(soon(5));
    s.toggle(now());
    assert!(s.plan(Some(copenhagen()), false, now() + 300).is_some());
}

#[test]
fn far_away_only_open_meteo_is_asked() {
    let mut s = State::default();
    let london = ("London".into(), 51.5, -0.1);
    let ask = s.plan(Some(london), true, now()).unwrap();
    assert!(ask.met.is_none() && ask.wide);
    // MET Norway says itself where the Nordics end.
    let mut s = State::default();
    assert!(s.plan(Some(copenhagen()), true, now()).is_some());
    s.take(answer(Said::Outside, Some(wide())), now());
    assert_eq!(s.rain(now()).unwrap().source, Source::OpenMeteo);
    let next = s.plan(Some(copenhagen()), true, now() + 900).unwrap();
    assert!(next.met.is_none() && next.wide);
}

#[test]
fn one_service_fills_in_for_the_other() {
    let mut s = State::default();
    assert!(s.plan(Some(copenhagen()), true, now()).is_some());
    s.take(answer(Said::Failed, Some(wide())), now());
    assert_eq!(s.rain(now()).unwrap().source, Source::OpenMeteo);
    // An old forecast is not shown as if it were true. The next one is about to come.
    assert!(s.rain(now() + OLD).is_none() && s.waits(now() + OLD));
}

#[test]
fn a_failure_stays_in_sight_and_the_tries_get_fewer() {
    let mut s = State::default();
    let mut now = now();
    for rest in [90, 180, 360, 720, 900, 900] {
        let ask = s.plan(Some(copenhagen()), true, now);
        assert!(ask.is_some_and(|ask| ask.met.is_some() && ask.wide));
        let mut lost = answer(Said::Failed, None);
        lost.wide = Some(None);
        if let Some(met) = &mut lost.met {
            met.wait = LOST
        }
        s.take(lost, now);
        assert!(!s.waits(now));
        assert!(s.plan(Some(copenhagen()), true, now + rest - 1).is_none());
        now += rest
    }
    // It does not look as if the first one was on its way.
    assert!(s.plan(Some(copenhagen()), true, now).is_some() && !s.waits(now));
}

#[test]
fn an_answer_for_the_place_before_is_dropped() {
    let mut s = with(soon(5));
    s.toggle(now());
    let oslo: Place = ("Oslo".into(), 59.9, 10.7);
    assert!(s.plan(Some(oslo), true, now()).is_some());
    assert_eq!(at(&s), None);
    s.take(answer(Said::Rain(soon(1)), None), now());
    assert!(s.rain(now()).is_none());
}

#[test]
fn the_reminder_comes_ten_minutes_before() {
    let mut s = with(soon(5));
    s.toggle(now());
    let at = at(&s).unwrap();
    assert_eq!(clock(at), "14:40");
    assert_eq!(s.remind(at - 1), None);
    let told = s.remind(at).unwrap();
    assert_eq!((clock(told.start), told.missed), ("14:50".into(), false));
    // Only once, and the card stays until somebody saw it.
    assert_eq!(s.remind(at + 1), None);
    assert!(s.reminder().is_none() && s.told(at + 1).is_some());
    assert!(s.told(told.start + STAYS).is_none());
    s.dismiss();
    assert!(s.told(at + 1).is_none());
}

#[test]
fn a_touch_takes_it_back() {
    let mut s = with(soon(5));
    s.toggle(now());
    s.toggle(now());
    assert!(s.reminder().is_none());
    assert_eq!(s.remind(now() + 900), None);
}

#[test]
fn rain_that_is_close_is_told_later_or_not_at_all() {
    let mut s = with(soon(2));
    s.toggle(now());
    assert_eq!(at(&s), Some(now() + 300));
    let mut s = with(soon(1));
    assert!(!s.can_remind(now()));
    s.toggle(now());
    assert!(s.reminder().is_none());
    assert!(!with(rain(&[1.; 24])).can_remind(now()));
}

#[test]
fn the_reminder_follows_the_forecast() {
    let mut s = with(rain(&[0.; 24]));
    s.toggle(now());
    assert_eq!(s.remind(now()), None);
    assert_eq!(at(&s), None);
    // Later there is rain in it, then it comes sooner, then at once.
    for (steps, later) in [(8, 1800), (6, 1200)] {
        s.take(answer(Said::Rain(soon(steps)), None), now());
        assert_eq!(s.remind(now()), None);
        assert_eq!(at(&s), Some(now() + later));
    }
    s.take(answer(Said::Rain(soon(0)), None), now());
    assert_eq!(s.remind(now()).unwrap().start, now());
}

#[test]
fn the_reminder_comes_without_a_connection() {
    let mut s = with(soon(20));
    s.toggle(now());
    let at = at(&s).unwrap();
    assert!(s.story(at).is_none());
    assert_eq!(s.remind(at - 1), None);
    assert!(!s.remind(at).unwrap().missed);
}

#[test]
fn rain_that_came_while_margo_was_closed_is_told_as_missed() {
    let mut s = with(soon(5));
    s.toggle(now());
    let mut later = State {
        loaded: true,
        reminder: s.reminder.take(),
        ..State::default()
    };
    assert!(later.remind(now() + 7200).unwrap().missed);
    // That is a message, and no card.
    assert!(later.told(now() + 7200).is_none());
}
