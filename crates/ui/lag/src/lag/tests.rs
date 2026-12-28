use super::*;
use hour::top;

/// The widgets of the open screen.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[s.page].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    el().size(w, h).children(widgets)
}

fn run(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

#[test]
fn a_touch_shows_the_last_hour_and_the_way_again() {
    let mut rt = run(whole);
    let id = rt.state.layouts[0][0].id;
    for hour in [true, false] {
        let button = format!("lag-{}-{id}", i32::from(hour));
        testing::tap(&mut rt, &button);
        assert_eq!(rt.state.lag.lock().unwrap().hour, hour);
    }
}

#[test]
fn nobody_else_may_touch_it() {
    let rt = run(|s| {
        whole(s);
        s.access.viewer = true
    });
    let id = rt.state.layouts[0][0].id;
    assert!(rt.find(&format!("lag-1-{id}")).is_none());
}

#[test]
fn every_size_has_room_for_fingers() {
    for w in 6..=48 {
        for h in 4..=12 {
            let r = layout::rect(kinds::LAG, 0, 0, w, h);
            if !r.legal() {
                continue;
            }
            for hour in [false, true] {
                let rt = run(|s: &mut Deck| {
                    with(s, State::sample(now()), &[[0, 0, w, h]]);
                    s.lag.lock().unwrap().hour = hour
                });
                for e in rt.elements() {
                    if e.key.as_deref().is_some_and(|key| key.starts_with("lag-")) {
                        let [_, _, bw, bh] = e.rect;
                        assert!(bw >= 68. && bh >= 68., "{w} x {h}: {bw} x {bh}");
                    }
                }
            }
        }
    }
}

#[test]
fn the_title_says_whose_fault_it_is() {
    let said = |scene: fn(&mut Deck)| {
        let mut s = init();
        scene(&mut s);
        let state = s.lag.lock().unwrap();
        title(state.verdict(), state.way().vpn)
    };
    assert_eq!(said(whole), "It is them");
    assert_eq!(said(home), "It is you");
    assert_eq!(said(vpn), "It is your VPN");
    assert_eq!(said(fine), "All is well");
    assert_eq!(said(quiet), "No answer");
    assert_eq!(said(offline), "No network");
    assert_eq!(said(helpless), "Program missing");
}

#[test]
fn times_and_scales_are_easy_to_read() {
    assert_eq!([0.4, 1.2, 148.3].map(time), ["<1 ms", "1 ms", "148 ms"]);
    assert_eq!([3., 50., 153., 1200.].map(top), [20., 50., 200., 2000.]);
}
