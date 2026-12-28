use super::*;
use bars::{bars, until};
use margo_ui_kit::power::{Choice, Field, Told, Zone};

/// The widgets of the open screen, below the card.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[s.page].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    let page = el().size(w, h).children(widgets);
    match needs::show(s, need(s).into_iter().collect(), w, h) {
        Some(card) => page.child(card),
        None => page,
    }
}

fn run(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn key(rt: &rune::Runtime<Deck>, name: &str) -> String {
    format!("power-{name}-{}", rt.state.layouts[0][0].id)
}

fn asked(rt: &rune::Runtime<Deck>) -> bool {
    rt.state.power.lock().unwrap().reminder().is_some()
}

#[test]
fn a_touch_reminds_and_another_takes_it_back() {
    let small = |s: &mut Deck| with(s, State::sample(now()), &[[0, 0, 18, 4]]);
    for scene in [whole, small] {
        let mut rt = run(scene);
        let button = key(&rt, "remind");
        testing::tap(&mut rt, &button);
        assert!(asked(&rt));
        testing::tap(&mut rt, &button);
        assert!(!asked(&rt));
    }
}

#[test]
fn a_touch_asks_again_when_nothing_came() {
    let rt = run(whole);
    assert!(rt.find(&key(&rt, "again")).is_none());
    let mut rt = run(silent);
    let again = key(&rt, "again");
    testing::tap(&mut rt, &again);
    assert_eq!(rt.state.power.lock().unwrap().why(), Why::Waits);
    assert!(rt.find(&again).is_none());
}

#[test]
fn a_touch_chooses_what_to_start() {
    let mut rt = run(whole);
    for i in [2, 1, 0] {
        let button = key(&rt, &format!("job-{i}"));
        testing::tap(&mut rt, &button);
        assert_eq!(rt.state.power.lock().unwrap().job(), i);
    }
}

#[test]
fn there_are_no_buttons_without_a_use() {
    for scene in [outside, silent, soon, no_place] {
        let rt = run(scene);
        assert!(rt.find(&key(&rt, "remind")).is_none());
        assert!(rt.find(&key(&rt, "job-0")).is_none());
    }
    let viewer = |s: &mut Deck| {
        whole(s);
        s.access.viewer = true
    };
    let rt = run(viewer);
    assert!(rt.find(&key(&rt, "job-0")).is_none());
    // Now is the best time, so there is nothing to wait for.
    let rising = |s: &mut Deck| {
        let state = State::sampled(now(), 3600, &[1., 2., 3., 4., 5.]);
        with(s, state, &[[0, 0, 48, 12]])
    };
    let rt = run(rising);
    assert!(rt.find(&key(&rt, "remind")).is_none());
    assert!(rt.find(&key(&rt, "job-0")).is_some());
}

#[test]
fn every_size_has_room_for_fingers() {
    for w in 6..=48 {
        for h in 4..=12 {
            let r = layout::rect(kinds::POWER, 0, 0, w, h);
            if !r.legal() {
                continue;
            }
            let rt = run(|s: &mut Deck| with(s, State::sample(now()), &[[0, 0, w, h]]));
            let is_button = |key: &str| key.starts_with("power-");
            for e in rt.elements() {
                if e.key.as_deref().is_some_and(is_button) {
                    let [_, _, bw, bh] = e.rect;
                    assert!(
                        bw >= 68. && bh >= 68.,
                        "{:?} in {w} x {h}: {bw} x {bh}",
                        e.key
                    );
                }
            }
        }
    }
}

fn told(at: i64, missed: bool) -> Told {
    Told {
        job: 0,
        at,
        until: at + 7200,
        missed,
    }
}

#[test]
fn the_card_goes_when_somebody_closes_it() {
    let mut rt = run(telling);
    assert!(waits(&rt.state));
    assert!(rt.find("need").is_some());
    rt.state.needs.settle();
    testing::tap(&mut rt, "power-dismiss");
    assert!(!waits(&rt.state));
}

fn copenhagen() -> Zone {
    service::area("DK2").unwrap().zone()
}

/// Five in the afternoon there.
const FIVE: i64 = 1_798_387_200;

#[test]
fn the_card_says_what_to_start() {
    let [title, about] = card::says(&told(FIVE, false), copenhagen());
    assert_eq!(title, "Start the dishwasher now");
    assert_eq!(about, "Power is cheapest from 17:00 until 19:00");
}

#[test]
fn without_a_display_there_is_a_message() {
    let mut s = init();
    s.active = true;
    // The card on the display says it.
    card::tell(&mut s, &told(FIVE, false));
    assert!(s.notices.all.is_empty());
    s.active = false;
    card::tell(&mut s, &told(FIVE, false));
    s.active = true;
    card::tell(&mut s, &told(FIVE, true));
    assert_eq!(s.notices.all.len(), 2);
    assert!(s.notices.all.iter().all(|n| n.until.is_none()));
}

fn quarters(count: i64) -> Vec<Slot> {
    let one = |i| Slot {
        at: FIVE + i * 900,
        until: FIVE + (i + 1) * 900,
        price: i as f64,
    };
    (0..count).map(one).collect()
}

#[test]
fn bars_are_as_short_as_there_is_room_for() {
    let slots = quarters(96);
    let long = |w: f32| {
        let bars = bars(&slots, FIVE + 1000, copenhagen(), w);
        // They begin with the whole hour and leave nothing out.
        assert_eq!(bars[0].at, FIVE);
        assert_eq!(bars.last().unwrap().until, FIVE + 86_400);
        (bars[0].until - bars[0].at) / 60
    };
    assert_eq!(
        [2400., 1200., 900., 270., 140., 90.].map(long),
        [15, 30, 60, 60, 120, 180]
    );
    let hour = bars(&slots, FIVE, copenhagen(), 900.);
    assert_eq!(hour[0].price, Some(1.5));
}

#[test]
fn a_price_that_is_not_known_leaves_a_gap() {
    let mut slots = quarters(12);
    slots.remove(5);
    let all = bars(&slots, FIVE, copenhagen(), 900.);
    assert_eq!(all.len(), 12);
    assert_eq!(all.iter().filter(|b| b.price.is_none()).count(), 1);
}

#[test]
fn the_title_says_how_far_the_prices_go() {
    let zone = copenhagen();
    let said = |hours: i64| until(FIVE + hours * 3600, FIVE, zone);
    assert_eq!(said(7), "Until midnight");
    assert_eq!(said(24), "Until tomorrow at 17:00");
    assert_eq!(said(31), "Until midnight tomorrow");
    assert_eq!(said(3), "Until 20:00");
}

#[test]
fn the_settings_say_where_it_works() {
    let said = |state: &State| settings::help(state);
    let far = said(&State::outside());
    assert!(far.contains("Vancouver") && far.contains("30 countries"));
    let mut s = State::sample(now());
    assert!(said(&s).starts_with("Denmark · DK2"));
    s.keep(|kept| kept.choice = Choice::Area("FI".into()));
    assert!(said(&s).contains("only for yourself"));
    // As many as the texts say.
    let mut countries: Vec<String> = service::AREAS
        .iter()
        .map(|a| a.name().split(" · ").next().unwrap().to_owned())
        .filter(|name| name != "Northern Ireland")
        .collect();
    countries.sort();
    countries.dedup();
    assert_eq!(countries.len(), 30, "{countries:?}");
}

#[test]
fn another_country_has_other_fees() {
    let mut s = init();
    whole(&mut s);
    service::select(&mut s);
    let add = |s: &Deck| s.power_setup.form.field(Field::Add).text.clone();
    assert_eq!(add(&s), "0.8");
    let choose = |s: &mut Deck, id: &str| {
        let choice = Choice::Area(id.into());
        s.power.lock().unwrap().keep(|kept| kept.choice = choice);
        service::follow(s)
    };
    choose(&mut s, "DE");
    assert_eq!(add(&s), "");
    choose(&mut s, "DK1");
    assert_eq!(add(&s), "0.8");
}
