use super::*;
use margo_ui_kit::used::Service;

fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[0].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    el().size(w, h).children(widgets)
}

fn show(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn key(rt: &rune::Runtime<Deck>, name: &str) -> String {
    format!("{name}-{}", rt.state.layouts[0][0].id)
}

fn tap(rt: &mut rune::Runtime<Deck>, name: &str) {
    let key = key(rt, name);
    testing::tap(rt, &key)
}

fn has(rt: &rune::Runtime<Deck>, name: &str) -> bool {
    rt.find(&key(rt, name)).is_some()
}

/// What the helper was asked to do.
fn orders(rt: &rune::Runtime<Deck>) -> Vec<String> {
    let hub = rt.state.links.lock().unwrap();
    let words = |o: &serde_json::Value| format!("{} {}", o["id"], o["act"]).replace('"', "");
    hub.orders.iter().map(words).collect()
}

#[test]
fn every_size_and_state_draws() {
    let mut long = House::sample();
    long.receive(&serde_json::json!({
        "rooms": ["A very long name of a room that somebody made"],
        "scenes": [],
        "things": [{"id":"climate.x","name":"A very long name of a thing","sort":"heat",
            "room":"A very long name of a room that somebody made","state":"gone"}],
    }));
    let homes: [&dyn Fn(&mut Deck, &[[i32; 4]]); 3] = [
        &|s, places| with(s, House::sample(), places),
        &|s, places| with(s, House::default(), places),
        &|s, places| {
            with(s, House::sample(), places);
            let id = s.layouts[0][0].id;
            s.work.set(
                id,
                "heat,locks,covers,lights,plugs,vacuums,sensors,scenes".into(),
                0,
            )
        },
    ];
    for size in [
        [6, 4],
        [6, 12],
        [10, 5],
        [18, 12],
        [20, 4],
        [30, 9],
        [48, 12],
    ] {
        for home in homes {
            for open in ["climate.living", "cover.blinds", "vacuum.robot", ""] {
                show(|s| {
                    home(s, &[[0, 0, size[0], size[1]]]);
                    let id = s.layouts[0][0].id;
                    let open = Open::Thing(open.into());
                    s.links.lock().unwrap().house.open.insert(id, open);
                });
            }
        }
    }
    let long = std::cell::Cell::new(Some(long));
    show(|s| with(s, long.take().unwrap(), &[[0, 0, 6, 4]]));
}

#[test]
fn a_light_needs_one_touch_and_a_door_two() {
    let mut rt = show(whole);
    tap(&mut rt, "light.floor");
    assert_eq!(orders(&rt), ["light.floor off"]);
    for _ in 0..2 {
        tap(&mut rt, "lock.front");
        assert_eq!(orders(&rt).len(), 1);
    }
    std::thread::sleep(CALM);
    tap(&mut rt, "lock.front");
    assert_eq!(orders(&rt)[1], "lock.front unlock");
}

#[test]
fn heating_opens_and_gets_warmer() {
    let mut rt = show(whole);
    tap(&mut rt, "climate.living");
    // Its page slides in.
    for _ in 0..10 {
        rt.frame(0.1);
    }
    tap(&mut rt, "warmer");
    tap(&mut rt, "warmer");
    assert_eq!(orders(&rt), ["climate.living warm"; 2]);
    let goal = |rt: &rune::Runtime<Deck>| rt.state.links.lock().unwrap().house.things()[0].goal;
    assert_eq!(goal(&rt), Some(22.5));
    tap(&mut rt, "do-off");
    assert!(!has(&rt, "warmer") && has(&rt, "do-on"));
    tap(&mut rt, "sheet-back");
    assert!(!has(&rt, "do-on"));
}

#[test]
fn heating_can_be_turned_on_in_little_room() {
    let mut rt = show(|s| {
        let mut home = House::sample();
        assert!(home.act("climate.living", "off").is_some());
        with(s, home, &[[0, 0, 24, 4]])
    });
    tap(&mut rt, "climate.living");
    for _ in 0..10 {
        rt.frame(0.1);
    }
    tap(&mut rt, "do-on");
    assert_eq!(orders(&rt), ["climate.living on"]);
}

#[test]
fn a_room_shows_only_what_is_in_it() {
    let mut rt = show(whole);
    tap(&mut rt, "room-Kitchen");
    assert!(has(&rt, "switch.coffee") && !has(&rt, "lock.front"));
    tap(&mut rt, "scene.movie");
    assert_eq!(orders(&rt), ["scene.movie on"]);
    // A small widget asks for the room on a page of its own.
    let mut rt = show(|s| with(s, House::sample(), &[[0, 0, 9, 12]]));
    tap(&mut rt, "rooms");
    tap(&mut rt, "enter-Hall");
    assert!(has(&rt, "lock.front") && !has(&rt, "light.floor"));
}

#[test]
fn who_only_watches_changes_nothing() {
    let rt = show(|s| {
        whole(s);
        s.access.viewer = true
    });
    assert!(!has(&rt, "light.floor") && !has(&rt, "scene.movie"));
}

#[test]
fn hue_is_not_enough() {
    let rt = show(|s| {
        whole(s);
        let mut hub = s.links.lock().unwrap();
        hub.used.remove(Service::Home);
        hub.used.add(Service::Hue);
    });
    assert!(rt.find(&format!("set-up-{}", kinds::HOUSE)).is_some());
}
