use super::*;
use margo_ui_kit::rain::Told;

/// The widgets of the open screen, below the card.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[s.page].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    let page = el().size(w, h).children(widgets);
    match card(s, w, h) {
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

fn button(rt: &rune::Runtime<Deck>, widget: usize) -> String {
    format!("rain-tell-{}", rt.state.layouts[0][widget].id)
}

fn asked(rt: &rune::Runtime<Deck>) -> bool {
    rt.state.rain.lock().unwrap().reminder().is_some()
}

fn told(start: i64, missed: bool) -> Told {
    Told {
        start,
        snow: false,
        place: "Copenhagen".into(),
        missed,
    }
}

#[test]
fn a_touch_asks_margo_and_another_takes_it_back() {
    // In a wide one, and in the smallest, where the button is only a bell.
    for widget in [0, 5] {
        let mut rt = run(sizes);
        assert!(!asked(&rt));
        let key = button(&rt, widget);
        testing::tap(&mut rt, &key);
        assert!(asked(&rt));
        testing::tap(&mut rt, &key);
        assert!(!asked(&rt));
    }
}

#[test]
fn there_is_no_button_without_a_use() {
    for scene in [wet, silent, soon, no_place] {
        let rt = run(scene);
        assert!(rt.find(&button(&rt, 0)).is_none());
    }
    let viewer = |s: &mut Deck| {
        whole(s);
        s.access.viewer = true
    };
    let rt = run(viewer);
    assert!(rt.find(&button(&rt, 0)).is_none());
    // No rain in sight is no reason not to ask.
    let rt = run(dry);
    assert!(rt.find(&button(&rt, 0)).is_some());
}

#[test]
fn every_size_has_room_for_fingers() {
    for w in 6..=48 {
        for h in 4..=12 {
            let r = layout::rect(kinds::RAIN, 0, 0, w, h);
            if !r.legal() {
                continue;
            }
            let [_, _, pw, ph] = r.pixels(2560., 720.);
            let p = Pen::new(r, pw, ph, [300., 200.], 1.25);
            assert!(BUTTON * p.u >= 68., "{w} x {h}: {}", BUTTON * p.u);
        }
    }
}

#[test]
fn the_card_goes_when_somebody_closes_it() {
    let mut rt = run(telling);
    assert!(waits(&rt.state));
    assert!(rt.find("rain-alert").is_some());
    testing::tap(&mut rt, "rain-dismiss");
    assert!(!waits(&rt.state));
}

#[test]
fn the_card_counts_down() {
    let at = 1_798_393_500;
    let said = |now| card::says(&told(at, false), now)[0].clone();
    assert_eq!(said(at - 600), "Rain in 10 min");
    assert_eq!(said(at - 30), "Rain in 1 min");
    assert_eq!(said(at), "It rains now");
}

#[test]
fn without_a_display_there_is_a_message() {
    let mut s = init();
    let at = 1_798_393_500;
    s.active = true;
    // The card on the display says it.
    watch::tell(&mut s, &told(at, false), at - 600);
    assert!(s.notices.all.is_empty());
    s.active = false;
    watch::tell(&mut s, &told(at, false), at - 600);
    s.active = true;
    watch::tell(&mut s, &told(at, true), at + 6000);
    assert_eq!(s.notices.all.len(), 2);
    assert!(s.notices.all.iter().all(|n| n.until.is_none()));
}

#[test]
fn a_line_that_is_too_long_gets_smaller() {
    let text = "Then rain until after 16:25, heaviest at 16:20.";
    assert_eq!(fits(text, 30., 600., 2, 1.), 30.);
    let size = fits(text, 30., 280., 2, 1.);
    assert!(size < 30.);
    let lines = pen::wrap(text, size * 0.86, 280., 2);
    assert!(lines.iter().all(|l| pen::width(l, size * 0.86) <= 280.));
}
