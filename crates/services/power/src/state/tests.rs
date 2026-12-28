use super::*;
use chrono::NaiveDate;
use margo_platform::profiles;

const COPENHAGEN: &str = "Europe/Copenhagen";

/// 27 December 2026 at 10 in the morning in Copenhagen.
const NOW: i64 = 1_798_362_000;

fn copenhagen() -> Place {
    ("Copenhagen".into(), 55.68, 12.57)
}

/// The prices from midnight on, for so many hours.
fn hours(count: i64) -> Vec<Slot> {
    let start = NOW - 10 * HOUR;
    let one = |i| Slot {
        at: start + i * HOUR,
        until: start + (i + 1) * HOUR,
        price: 1. + (i % 5) as f64 / 10.,
    };
    (0..count).map(one).collect()
}

fn ready() -> State {
    let mut s = State {
        loaded: true,
        ..State::default()
    };
    assert!(matches!(
        s.plan(Some(copenhagen()), true, NOW),
        Some(Ask::Zone(_))
    ));
    s.take(Answer::Zone(copenhagen(), Some(COPENHAGEN.into())), NOW);
    s
}

fn here() -> &'static Area {
    area("DK2").unwrap()
}

fn plan(s: &mut State, seen: bool, now: i64) -> Option<(NaiveDate, bool)> {
    match s.plan(Some(copenhagen()), seen, now)? {
        Ask::Prices {
            area,
            today,
            tomorrow,
        } => {
            assert_eq!(area.id, "DK2");
            Some((today, tomorrow))
        }
        Ask::Zone(_) => None,
    }
}

#[test]
fn the_place_decides_whom_to_ask() {
    let mut s = ready();
    assert_eq!((s.area().unwrap().id, s.money().code), ("DK2", "DKK"));
    assert_eq!(s.why(), Why::Waits);
    let (today, tomorrow) = plan(&mut s, true, NOW).unwrap();
    assert_eq!(today.to_string(), "2026-12-27");
    assert!(!tomorrow);
    // One question at a time.
    assert!(plan(&mut s, true, NOW).is_none());
    s.take(Answer::Prices(here(), Some(hours(24))), NOW);
    assert_eq!(s.prices(NOW).unwrap().slots.len(), 24);
    // Another place has another area and currency.
    let oslo: Place = ("Oslo".into(), 59.91, 10.75);
    assert!(matches!(
        s.plan(Some(oslo.clone()), true, NOW),
        Some(Ask::Zone(_))
    ));
    assert!(s.prices(NOW).is_none());
    s.take(Answer::Zone(oslo, Some("Europe/Oslo".into())), NOW);
    assert_eq!((s.area().unwrap().id, s.money().code), ("NO1", "NOK"));
}

#[test]
fn nobody_is_asked_more_often_than_prices_change() {
    let mut s = ready();
    // Not while nobody sees the widget.
    assert!(plan(&mut s, false, NOW).is_none());
    assert!(plan(&mut s, true, NOW).is_some());
    s.take(Answer::Prices(here(), Some(hours(24))), NOW);
    let noon = NOW + 2 * HOUR;
    assert!(plan(&mut s, true, noon).is_none());
    // At one o'clock there can be prices for tomorrow.
    let one = NOW + 3 * HOUR;
    assert!(plan(&mut s, true, one).unwrap().1);
    s.take(Answer::Prices(here(), Some(hours(24))), one);
    assert!(plan(&mut s, true, one + AGAIN - 1).is_none());
    assert!(plan(&mut s, true, one + AGAIN).is_some());
    s.take(Answer::Prices(here(), Some(hours(48))), one + AGAIN);
    // Then all is known until one o'clock tomorrow.
    assert!(plan(&mut s, true, one + 23 * HOUR).is_none());
    assert!(plan(&mut s, true, one + 24 * HOUR).is_some());
}

#[test]
fn a_service_that_fails_gets_a_rest() {
    let mut s = ready();
    let mut now = NOW;
    for rest in [90, 180, 360] {
        assert!(plan(&mut s, true, now).is_some());
        s.take(Answer::Prices(here(), None), now);
        assert_eq!(s.why(), Why::Silent);
        assert!(plan(&mut s, true, now + rest - 1).is_none());
        now += rest
    }
    // A clock that was set back does not stop it.
    assert!(plan(&mut s, true, NOW).is_some());
    s.take(Answer::Prices(here(), Some(hours(24))), NOW);
    assert_eq!(s.fails, 0);
}

#[test]
fn an_answer_without_a_price_for_now_is_no_wait() {
    let mut s = ready();
    assert!(plan(&mut s, true, NOW).is_some());
    s.take(Answer::Prices(here(), Some(Vec::new())), NOW);
    assert_eq!(s.why(), Why::Silent);
}

#[test]
fn a_touch_asks_again() {
    let mut s = ready();
    assert!(plan(&mut s, true, NOW).is_some());
    s.take(Answer::Prices(here(), None), NOW);
    s.again(NOW + 1);
    assert!(plan(&mut s, true, NOW + 1).is_none());
    s.again(NOW + 10);
    assert_eq!(s.why(), Why::Waits);
    assert!(plan(&mut s, true, NOW + 10).is_some());
    s.take(Answer::Prices(here(), None), NOW + 11);
    assert_eq!(s.why(), Why::Silent);
}

#[test]
fn an_answer_for_the_area_before_is_dropped() {
    let mut s = ready();
    assert!(plan(&mut s, true, NOW).is_some());
    s.keep(|kept| kept.choice = Choice::Area("DE".into()));
    s.take(Answer::Prices(here(), Some(hours(24))), NOW);
    assert!(s.prices(NOW).is_none());
    // And the new one is asked for at once.
    assert!(matches!(
        s.plan(Some(copenhagen()), true, NOW),
        Some(Ask::Prices { area, .. }) if area.id == "DE"
    ));
    assert_eq!(s.money().code, "EUR");
}

#[test]
fn far_away_people_type_their_own() {
    let mut s = State::outside();
    let place = s.place.clone();
    assert_eq!((s.why(), s.money().code), (Why::Outside, "CAD"));
    assert!(s.plan(place, true, NOW).is_none());
    s.keep(|kept| kept.choice = Choice::Own);
    assert_eq!(s.why(), Why::Untyped);
    assert!(s.prices(NOW).is_none());
    let s = State::typed();
    let prices = s.prices(NOW).unwrap();
    assert_eq!((prices.adds, prices.slots.len()), (Adds::Own, 96));
    // Without a place too, on the clock of this computer.
    let mut s = State {
        loaded: true,
        ..State::default()
    };
    assert_eq!(s.why(), Why::NoPlace);
    s.keep(|kept| {
        kept.choice = Choice::Own;
        kept.own.usual = Some(2.)
    });
    assert_eq!(s.prices(NOW).unwrap().money.price_unit(2.), "2.00");
}

#[test]
fn the_widget_knows_what_is_in_the_price() {
    let mut s = State::priced("DK1", NOW, HOUR, &[0.5, -0.2]);
    let look = |s: &State| {
        let prices = s.prices(NOW).unwrap();
        let price = |i: usize| (prices.slots[i].price * 1000.).round() / 1000.;
        (prices.adds, price(0), price(1))
    };
    assert_eq!(look(&s), (Adds::Nothing, 0.5, -0.2));
    let mut fees = |add, tax| {
        let currency = "DKK".into();
        s.keep(|kept| kept.fees = Fees { currency, add, tax });
        look(&s)
    };
    assert_eq!(fees(0., 25.), (Adds::Tax, 0.625, -0.25));
    assert_eq!(fees(1., 0.), (Adds::Transport, 1.5, 0.8));
    assert_eq!(fees(1., 25.), (Adds::Both, 1.875, 1.));
    // The British tariff has both in it already.
    let s = State::priced("GB-C", NOW, 1800, &[0.2; 4]);
    assert_eq!(s.prices(NOW).unwrap().adds, Adds::Both);
}

#[test]
fn it_says_when_to_start_and_how_much_that_saves() {
    let mut s = State::sample(NOW);
    let advice = |s: &State| s.advice(&s.prices(NOW).unwrap(), NOW).unwrap();
    let dish = advice(&s);
    assert_eq!(dish.at, NOW + 10 * HOUR);
    assert_eq!(dish.until, dish.at + 2 * HOUR);
    // Two hours now cost 3.125 on average, and 1.075 then.
    assert!((dish.less - (3.125 - 1.075) * 1.1).abs() < 1e-6);
    s.keep(|kept| {
        kept.job = 2;
        kept.jobs[2].kwh = 10.
    });
    assert_eq!(advice(&s).at, NOW + 8 * HOUR);
    // What saves nothing can start now.
    s.keep(|kept| kept.jobs[2].kwh = 0.);
    assert_eq!((advice(&s).at, advice(&s).less), (NOW, 0.));
    // Prices are not known for a whole day and a half.
    let short = State::sampled(NOW, HOUR, &[2., 1.]);
    s.known = short.known;
    assert!(s.advice(&s.prices(NOW).unwrap(), NOW).is_none());
}

#[test]
fn the_reminder_comes_when_it_is_time() {
    let mut s = State::sample(NOW);
    assert!(s.can_remind(NOW));
    s.toggle(NOW);
    let at = s.reminder().unwrap().at;
    assert_eq!(at, NOW + 10 * HOUR);
    assert!(s.remind(at - 1).is_empty());
    // Nobody has to be asked for it, and new prices do not move it.
    s.known = None;
    let told = s.remind(at);
    assert_eq!((told[0].job, told[0].missed), (0, false));
    assert!(s.remind(at + 1).is_empty() && s.reminder().is_none());
    // The card stays while it would run, or until somebody closes it.
    assert!(s.told(at + 2 * HOUR - 1).is_some() && s.told(at + 2 * HOUR).is_none());
    s.dismiss(at + 5);
    assert!(s.told(at + 6).is_none());
}

#[test]
fn a_second_touch_takes_it_back() {
    let mut s = State::sample(NOW);
    s.toggle(NOW);
    // The car has a reminder of its own.
    s.keep(|kept| kept.job = 2);
    assert!(s.reminder().is_none());
    s.toggle(NOW);
    s.toggle(NOW);
    assert!(s.reminder().is_none());
    s.keep(|kept| kept.job = 0);
    s.toggle(NOW);
    assert!(s.remind(NOW + 20 * HOUR).is_empty());
}

#[test]
fn there_is_nothing_to_remind_of_when_now_is_best() {
    let mut s = State::sampled(NOW, HOUR, &[1., 2., 3., 4.]);
    assert!(!s.can_remind(NOW));
    s.toggle(NOW);
    assert!(s.reminder().is_none());
}

#[test]
fn it_is_all_still_there_after_a_restart() {
    let folder = std::env::temp_dir().join(format!("margo-power-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
    let mut before = State::sample(NOW);
    before.keep(|kept| kept.jobs[0].minutes = 90);
    before.toggle(NOW);
    let at = before.reminder().unwrap().at;
    let mut after = State::default();
    assert!(after.remind(NOW + 60).is_empty());
    assert_eq!(after.kept(), before.kept());
    assert!(!after.remind(at + 60)[0].missed);
    // It is told once, also after the next restart.
    assert!(State::default().remind(at + 120).is_empty());
    // What came while Margo was closed is a message and no card.
    before.keep(|_| {});
    let mut late = State::default();
    assert!(late.remind(at + HOUR)[0].missed);
    assert!(late.told(at + HOUR).is_none());
    // A file changed by hand cannot stop Margo.
    let text = r#"{"job":9,"reminders":[{"job":7,"at":1,"until":2}]}"#;
    std::fs::write(folder.join("power.json"), text).unwrap();
    let mut odd = State::default();
    assert!(odd.remind(NOW).is_empty());
    assert_eq!(odd.job(), JOBS - 1);
    std::fs::remove_dir_all(folder).unwrap();
}
