use super::*;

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
fn a_touch_shows_the_tyres_and_the_car_again() {
    let mut rt = run(whole);
    let button = format!("race-tyres-{}", rt.state.layouts[0][0].id);
    for tyres in [true, false] {
        testing::tap(&mut rt, &button);
        assert_eq!(rt.state.race.lock().unwrap().tyres, tyres);
    }
}

#[test]
fn nobody_else_may_touch_it() {
    let rt = run(|s| {
        whole(s);
        s.access.viewer = true
    });
    let id = rt.state.layouts[0][0].id;
    assert!(rt.find(&format!("race-tyres-{id}")).is_none());
}

#[test]
fn every_size_can_be_touched() {
    for w in 6..=48 {
        for h in 6..=12 {
            if !layout::rect(kinds::RACE, 0, 0, w, h).legal() {
                continue;
            }
            for tyres in [false, true] {
                let rt = run(|s: &mut Deck| {
                    with(s, State::sample(), &[[0, 0, w, h]]);
                    s.race.lock().unwrap().tyres = tyres
                });
                let id = rt.state.layouts[0][0].id;
                let key = format!("race-tyres-{id}");
                let mut all = rt.elements().into_iter();
                let place = all.find(|e| e.key.as_deref() == Some(&key));
                let [_, _, bw, bh] = place.expect("no place to touch").rect;
                assert!(bw >= 68. && bh >= 68., "{w} x {h}: {bw} x {bh}");
            }
        }
    }
}

#[test]
fn it_only_hurries_for_a_real_race_on_screen() {
    let mut s = init();
    assert_eq!(frame_delay(&s), 0);
    // A picture stands still.
    whole(&mut s);
    assert_eq!(frame_delay(&s), 0);
}

#[test]
fn numbers_as_people_read_them() {
    assert_eq!([72_406, 5_020].map(clock), ["1:12.406", "0:05.020"]);
    assert_eq!(
        [-284., 0., 1502.].map(apart),
        ["−0.284", "+0.000", "+1.502"]
    );
}
