use super::*;
use serde_json::Value;
use used::Service;

const KINDS: std::ops::RangeInclusive<usize> = kinds::UNIFI_INTERNET..=kinds::UNIFI_DEVICES;

/// The widgets of the open screen, below the card.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[s.page].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    let page = el().size(w, h).children(widgets);
    match needs::show(s, needs(s), w, h) {
        Some(card) => page.child(card),
        None => page,
    }
}

fn show(s: Deck) -> rune::Runtime<Deck> {
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn run(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    show(s)
}

/// The key of something in a widget of the first screen.
fn key(rt: &rune::Runtime<Deck>, widget: usize, name: &str) -> String {
    format!("{name}-{}", rt.state.layouts[0][widget].id)
}

fn has(rt: &rune::Runtime<Deck>, widget: usize, name: &str) -> bool {
    rt.find(&key(rt, widget, name)).is_some()
}

fn tap(rt: &mut rune::Runtime<Deck>, widget: usize, name: &str) {
    let key = key(rt, widget, name);
    testing::tap(rt, &key)
}

fn hold(rt: &mut rune::Runtime<Deck>, widget: usize, name: &str) {
    let key = key(rt, widget, name);
    testing::hold(rt, &key)
}

fn orders(rt: &rune::Runtime<Deck>) -> Vec<Value> {
    rt.state.links.lock().unwrap().orders.clone()
}

fn last(rt: &rune::Runtime<Deck>) -> Value {
    orders(rt).pop().expect("an order")
}

fn know<T>(rt: &rune::Runtime<Deck>, f: impl Fn(&Unifi) -> T) -> T {
    f(&rt.state.links.lock().unwrap().unifi)
}

/// One widget alone on the screen.
fn alone(kind: usize, w: i32, h: i32, t: Unifi) -> Deck {
    let mut s = init();
    let mut hub = links::Hub::default();
    hub.used.add(Service::Unifi);
    hub.loaded = true;
    hub.unifi = t;
    *s.links.lock().unwrap() = hub;
    s.layouts[0] = vec![layout::placed(kind, 0, 0, w, h)];
    s
}

/// Nothing was read so far.
fn blank(state: &str) -> Unifi {
    let mut t = Unifi::default();
    t.state = state.into();
    t
}

/// The same, but the console answers.
fn empty() -> Unifi {
    let mut t = blank("ready");
    t.console = Unifi::sample().console;
    t
}

/// Much of everything, with long names.
fn crowd() -> Unifi {
    let long = "A very long name that somebody gave to it";
    let mut t = Unifi::sample();
    let clients = t.clients.as_mut().unwrap();
    let first = clients[0].clone();
    clients.extend((0..300).map(|i| Client {
        mac: format!("{i}"),
        name: format!("{long} {i}"),
        ..first.clone()
    }));
    for g in t.gear.as_mut().unwrap() {
        g.name = long.into()
    }
    let ports = t.ports.get_mut("switch").unwrap();
    let port = ports[0].clone();
    ports.extend((9..=52).map(|number| Port {
        number,
        ..port.clone()
    }));
    for c in t.cameras.as_mut().unwrap() {
        c.name = long.into()
    }
    let sensor = t.sensors[0].clone();
    t.sensors.extend((0..20).map(|i| Sensor {
        id: format!("s{i}"),
        name: long.into(),
        ..sensor.clone()
    }));
    let who = t.kept.people[0].clone();
    t.kept.people.extend((0..12).map(|i| Person {
        mac: format!("p{i}"),
        name: long.into(),
        ..who.clone()
    }));
    t
}

#[test]
fn every_size_and_state_draws() {
    let mut away = Unifi::sample();
    away.state = "lost".into();
    let mut out = Unifi::sample();
    out.flow.as_mut().unwrap().out = Some(now() - 4_000);
    out.wifi.as_mut().unwrap().portal = false;
    out.clients = None;
    let mut bare = empty();
    bare.console.protect = false;
    let mut states = vec![Unifi::default(), empty(), crowd(), away, out, bare];
    for state in ["refused", "changed", "old", "lost", "stopped"] {
        states.push(blank(state))
    }
    for scene in [trouble, urgent] {
        let mut s = init();
        scene(&mut s);
        states.push(s.links.lock().unwrap().unifi.clone())
    }
    for kind in KINDS {
        let [w, h, most_w, most_h] = layout::base_limits(kind);
        for (w, h) in [(w, h), (most_w, h), (w, most_h), (most_w, most_h)] {
            for t in &states {
                show(alone(kind, w, h, t.clone()));
            }
        }
    }
}

#[test]
fn everything_that_opens_draws_in_every_size() {
    let all: [(usize, &[Open]); 10] = [
        (
            kinds::UNIFI_DEVICES,
            &[
                Open::Device("02:Living room TV".into()),
                Open::Device("02:Desk computer".into()),
                Open::Device("02:Old laptop".into()),
                Open::Block("02:Living room TV".into()),
            ],
        ),
        (kinds::UNIFI_INTERNET, &[Open::Counts, Open::Clients]),
        (
            kinds::UNIFI_EQUIPMENT,
            &[Open::Gear("living".into()), Open::Gear("garden".into())],
        ),
        (kinds::UNIFI_NEW, &[Open::Client("02:new".into())]),
        (kinds::UNIFI_GUEST, &[Open::Large, Open::Times]),
        (
            kinds::UNIFI_PORTS,
            &[Open::Port(1), Open::Port(4), Open::Port(5)],
        ),
        (kinds::UNIFI_BELL, &[Open::Ring("ring-1".into())]),
        (kinds::UNIFI_CAMERAS, &[Open::Camera("garden".into())]),
        (
            kinds::UNIFI_HOME,
            &[
                Open::Person("02:Phone of Ida".into()),
                Open::Person("02:Phone of Maja".into()),
            ],
        ),
        (
            kinds::UNIFI_ROOMS,
            &[
                Open::Sensor("garage".into()),
                Open::Sensor("bedroom".into()),
            ],
        ),
    ];
    for (kind, opens) in all {
        let [w, h, most_w, most_h] = layout::base_limits(kind);
        for (w, h) in [(w, h), (most_w, h), (w, most_h), (most_w, most_h)] {
            for open in opens {
                for t in [Unifi::sample(), crowd()] {
                    let s = alone(kind, w, h, t);
                    let id = s.layouts[0][0].id;
                    let mut hub = s.links.lock().unwrap();
                    hub.unifi.open.insert(id, open.clone());
                    drop(hub);
                    show(s);
                }
            }
        }
    }
}

#[test]
fn what_is_open_may_go_away() {
    let mut s = init();
    network_open(&mut s);
    s.links.lock().unwrap().unifi.gear = Some(Vec::new());
    s.links.lock().unwrap().unifi.clients = Some(Vec::new());
    s.links.lock().unwrap().unifi.ports.clear();
    show(s);
}

#[test]
fn a_touch_on_the_graph_shows_that_moment() {
    let mut rt = run(network);
    let id = rt.state.layouts[0][0].id;
    let moment = |rt: &rune::Runtime<Deck>| know(rt, |t| t.open.get(&id).cloned());
    tap(&mut rt, 0, "unifi-graph");
    assert!(matches!(moment(&rt), Some(Open::Moment(_))));
    tap(&mut rt, 0, "unifi-graph");
    assert_eq!(moment(&rt), None);
    tap(&mut rt, 0, "unifi-clients");
    assert_eq!(moment(&rt), Some(Open::Clients));
    tap(&mut rt, 0, "sheet-back");
    assert_eq!(moment(&rt), None);
}

#[test]
fn a_restart_needs_a_hold() {
    let mut rt = run(network);
    tap(&mut rt, 1, "unifi-gear-living");
    tap(&mut rt, 1, "unifi-restart");
    assert!(orders(&rt).is_empty());
    hold(&mut rt, 1, "unifi-restart");
    let order = last(&rt);
    assert_eq!(
        (&order["op"], &order["id"]),
        (&"restart".into(), &"living".into())
    );
    assert!(know(&rt, |t| t.restarts("living")));
    assert!(!has(&rt, 1, "unifi-restart"), "once is enough");
}

#[test]
fn power_goes_off_only_after_a_hold() {
    let mut rt = run(network);
    // Nothing gets power from this one.
    tap(&mut rt, 4, "unifi-port-1");
    assert!(!has(&rt, 4, "unifi-power"));
    tap(&mut rt, 4, "sheet-back");
    tap(&mut rt, 4, "unifi-port-5");
    tap(&mut rt, 4, "unifi-power");
    assert!(orders(&rt).is_empty());
    hold(&mut rt, 4, "unifi-power");
    let order = last(&rt);
    assert_eq!((&order["op"], &order["port"]), (&"power".into(), &5.into()));
    assert!(!has(&rt, 4, "unifi-power"));
}

#[test]
fn a_device_is_told_about_until_it_is_back() {
    let mut rt = run(network);
    tap(&mut rt, 1, "unifi-gear-garden");
    assert!(!has(&rt, 1, "unifi-restart"), "nobody would hear it");
    tap(&mut rt, 1, "unifi-tell");
    assert!(know(&rt, |t| t.tells("garden")));
    tap(&mut rt, 1, "unifi-tell");
    assert!(know(&rt, |t| !t.tells("garden")));
}

#[test]
fn a_known_device_is_no_longer_new() {
    for open in [false, true] {
        let mut rt = run(network);
        if open {
            tap(&mut rt, 2, "unifi-stranger")
        }
        tap(&mut rt, 2, "unifi-know");
        assert!(know(&rt, |t| t.strangers().is_empty()));
        assert!(!has(&rt, 2, "unifi-know"));
    }
}

#[test]
fn a_new_code_works_as_long_as_was_chosen() {
    let mut rt = run(network);
    tap(&mut rt, 3, "unifi-code");
    tap(&mut rt, 3, "unifi-time-60");
    let order = last(&rt);
    assert_eq!(
        (&order["op"], &order["minutes"]),
        (&"code".into(), &60.into())
    );
    assert!(!has(&rt, 3, "unifi-time-60"));
    tap(&mut rt, 3, "unifi-scan");
    assert!(!has(&rt, 3, "unifi-code"), "the picture fills it");
    tap(&mut rt, 3, "unifi-scan");
    assert!(has(&rt, 3, "unifi-scan"));
}

#[test]
fn somebody_at_the_door_can_be_seen_and_put_away() {
    let mut rt = run(urgent);
    tap(&mut rt, 0, "unifi-light");
    let order = last(&rt);
    assert_eq!(
        (&order["op"], &order["on"]),
        (&"light".into(), &true.into())
    );
    tap(&mut rt, 0, "unifi-seen");
    assert!(know(&rt, |t| t.ringing().is_none()));
    tap(&mut rt, 0, "unifi-ring-ring-2");
    tap(&mut rt, 0, "sheet-back");
    assert!(has(&rt, 0, "unifi-ring-ring-2"));
}

#[test]
fn water_stays_until_somebody_saw_it() {
    let mut rt = run(urgent);
    assert!(waits(&rt.state));
    tap(&mut rt, 3, "unifi-seen");
    assert!(know(&rt, |t| t.leak().is_none()));
    assert!(has(&rt, 3, "unifi-sensor-basement"));
}

#[test]
fn a_card_leads_to_the_doorbell() {
    let mut rt = run(ringing);
    assert!(rt.find("need").is_some() && waits(&rt.state));
    rt.state.needs.settle();
    testing::tap(&mut rt, "unifi-alert-show");
    assert_eq!(rt.state.page, 0);
    assert!(rt.find("need").is_none(), "the widget shows it");
    let mut rt = run(ringing);
    rt.state.needs.settle();
    testing::tap(&mut rt, "unifi-alert-seen");
    assert!(rt.find("need").is_none() && !waits(&rt.state));
}

#[test]
fn without_a_doorbell_widget_nobody_is_disturbed() {
    let mut s = init();
    ringing(&mut s);
    s.layouts[0].clear();
    assert!(needs(&s).is_empty() && !waits(&s));
}

#[test]
fn a_card_fits_every_display() {
    let mut s = init();
    ringing(&mut s);
    for size in [(2560., 720.), (1920., 480.), (720., 2560.), (800., 480.)] {
        let mut rt = rune::Runtime::new(init(), view, size, rune::Env::new(true, 1.));
        rt.state.links = s.links.clone();
        rt.state.layouts = s.layouts.clone();
        rt.state.page = 1;
        rt.frame(0.);
        for key in ["unifi-alert-show", "unifi-alert-seen"] {
            let (x, y) = rt.find(key).unwrap();
            assert!((0. ..size.0).contains(&x) && (0. ..size.1).contains(&y));
        }
    }
}

#[test]
fn cameras_open_and_follow_each_other() {
    let mut rt = run(home);
    let id = rt.state.layouts[0][1].id;
    let open = |rt: &rune::Runtime<Deck>| know(rt, |t| t.open.get(&id).cloned());
    let is = |name: &str| Some(Open::Camera(name.into()));
    tap(&mut rt, 1, "unifi-camera-driveway");
    assert_eq!(open(&rt), is("driveway"));
    tap(&mut rt, 1, "unifi-next");
    assert_eq!(open(&rt), is("front"));
    tap(&mut rt, 1, "unifi-previous");
    tap(&mut rt, 1, "unifi-previous");
    assert_eq!(open(&rt), is("garage"));
    tap(&mut rt, 1, "unifi-whole");
    assert_eq!(open(&rt), None);
    // Where only one has room, a touch goes on to the next.
    let mut rt = show(alone(kinds::UNIFI_CAMERAS, 5, 4, Unifi::sample()));
    tap(&mut rt, 0, "unifi-whole");
    assert!(know(&rt, |t| t
        .open
        .values()
        .any(|o| Some(o.clone()) == is("front"))));
}

#[test]
fn people_and_rooms_are_told_about() {
    let mut rt = run(home);
    for (widget, name, id) in [
        (2, "unifi-person-02:Phone of Maja", "02:Phone of Maja"),
        (3, "unifi-sensor-garage", "garage"),
    ] {
        tap(&mut rt, widget, name);
        tap(&mut rt, widget, "unifi-tell");
        assert!(know(&rt, |t| t.tells(id)), "{id}");
        tap(&mut rt, widget, "sheet-back");
        assert!(has(&rt, widget, name));
    }
}

#[test]
fn who_only_watches_can_press_nothing() {
    for scene in [
        network,
        network_open,
        home,
        home_open,
        urgent,
        trouble,
        small,
        devices,
        devices_more,
        homelab,
    ] {
        let mut s = init();
        scene(&mut s);
        s.access.viewer = true;
        let rt = show(s);
        for i in 0..rt.state.layouts[0].len() {
            for name in [
                "unifi-restart",
                "unifi-power",
                "unifi-know",
                "unifi-code",
                "unifi-time-60",
                "unifi-light",
                "unifi-seen",
                "unifi-tell",
                "sheet-back",
                "unifi-scan",
                "unifi-block",
                "unifi-kick",
                "unifi-allow",
            ] {
                assert!(!has(&rt, i, name), "{name}");
            }
        }
    }
}

#[test]
fn a_finger_reaches_the_last_port_and_client() {
    let [w, h, ..] = layout::base_limits(kinds::UNIFI_PORTS);
    for (w, h) in [(w, h), (15, 5), (24, 12)] {
        let mut rt = show(alone(kinds::UNIFI_PORTS, w, h, crowd()));
        let last = key(&rt, 0, "unifi-port-52");
        testing::reach(&mut rt, &last);
        assert!(know(&rt, |t| t.open.values().any(|o| *o == Open::Port(52))));
    }
    let mut rt = show(alone(kinds::UNIFI_ROOMS, 10, 12, crowd()));
    let last = key(&rt, 0, "unifi-sensor-s19");
    testing::reach(&mut rt, &last);
    assert!(has(&rt, 0, "unifi-tell"));
}

/// The settings of one widget, as the main window shows them.
fn page(scene: fn(&mut Deck), widget: usize) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    s.layouts[0] = vec![s.layouts[0][widget]];
    let view = |s: &Deck, _: &mut rune::Cx<Deck>| {
        let mut layer = Vec::new();
        let rows = settings(s, s.layouts[0][0], &controls::kit(false), &mut layer);
        let page = rune::col().size(900., 900.).children(rows);
        el().size(900., 900.).child(page).children(layer)
    };
    let mut rt = rune::Runtime::new(s, view, (900., 900.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

#[test]
fn a_person_needs_a_phone_and_a_name() {
    let mut rt = page(home, 2);
    let count = |rt: &rune::Runtime<Deck>| know(rt, |t| t.kept.people.len());
    let before = count(&rt);
    rt.state.home.name = rune::TextEdit::new("Kim");
    testing::tap(&mut rt, "unifi-add");
    assert_eq!(count(&rt), before);
    // Not a phone that anybody carries now.
    rt.state.home.pick = "nothing".into();
    testing::tap(&mut rt, "unifi-add");
    assert_eq!(count(&rt), before);
    rt.state.home.pick = "02:Tablet".into();
    testing::tap(&mut rt, "unifi-add");
    assert_eq!(count(&rt), before + 1);
    assert!(rt.state.home.name.text.is_empty());
    testing::tap(&mut rt, "unifi-forget-02:Tablet");
    assert_eq!(count(&rt), before);
}

#[test]
fn a_port_gets_a_name_and_loses_it() {
    let mut rt = page(network, 4);
    rt.state.home.pick = port_key("switch", 6);
    rt.state.home.name = rune::TextEdit::new("Printer");
    testing::tap(&mut rt, "unifi-add");
    let name = |rt: &rune::Runtime<Deck>| know(rt, |t| t.kept.ports.get("switch/6").cloned());
    assert_eq!(name(&rt).as_deref(), Some("Printer"));
    testing::tap(&mut rt, "unifi-forget-switch/6");
    assert_eq!(name(&rt), None);
}

#[test]
fn every_widget_with_settings_draws_them() {
    for i in 0..5 {
        page(network, i);
        page(home, i.min(3));
    }
}

/// How many widgets or parts of them say that they wait.
fn shapes(rt: &rune::Runtime<Deck>) -> usize {
    let all = rt.elements().into_iter();
    all.filter(|e| e.label.as_deref() == Some("Loading"))
        .count()
}

#[test]
fn what_is_on_its_way_has_a_shape() {
    for scene in [network_soon, home_soon, open_soon, small_soon] {
        assert!(shapes(&run(scene)) > 2);
    }
    for scene in [network, network_open, network_more, home, home_open, small] {
        assert_eq!(shapes(&run(scene)), 0);
    }
    // What the console does not have is not waited for.
    let mut t = empty();
    let parts = ["flow", "gear", "clients", "wifi", "cameras", "sensors"];
    t.none = parts.map(String::from).into();
    for kind in KINDS {
        assert_eq!(shapes(&show(alone(kind, 12, 12, t.clone()))), 0, "{kind}");
    }
}

#[test]
fn a_shape_gives_way_to_what_it_stood_for() {
    let mut rt = run(open_soon);
    let before = shapes(&rt);
    let all = json!([{"mac":"a","name":"Phone","wifi":true}]);
    rt.state
        .links
        .lock()
        .unwrap()
        .unifi
        .receive(&json!({"clients":all}));
    rt.invalidate();
    rt.frame(0.016);
    assert!(shapes(&rt) < before);
    tap(&mut rt, 0, "sheet-back");
    assert!(has(&rt, 0, "unifi-clients"));
}

#[test]
fn the_library_shows_each_widget_with_something_in_it() {
    let s = alone(kinds::UNIFI_INTERNET, 12, 12, empty());
    let view = |s: &Deck, _: &mut rune::Cx<Deck>| {
        let item = |kind| layout::rect(kind, 0, 0, 0, 0);
        let all = KINDS.map(|kind| draw(s, item(kind), 190., 104., true));
        rune::col().size(900., 1000.).children(all)
    };
    let mut rt = rune::Runtime::new(s, view, (900., 1000.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert_eq!(shapes(&rt), 0);
}

#[test]
fn a_small_internet_opens_too() {
    // Too low for the numbers: a touch shows them.
    let mut rt = show(alone(kinds::UNIFI_INTERNET, 9, 4, Unifi::sample()));
    assert!(!has(&rt, 0, "unifi-clients"));
    tap(&mut rt, 0, "unifi-flip");
    let id = rt.state.layouts[0][0].id;
    assert!(know(&rt, |t| t.open.get(&id) == Some(&Open::Counts)));
    // Higher ones have the graph to touch, and lead to the devices.
    let mut rt = show(alone(kinds::UNIFI_INTERNET, 11, 6, Unifi::sample()));
    assert!(has(&rt, 0, "unifi-graph"));
    tap(&mut rt, 0, "unifi-clients");
    let id = rt.state.layouts[0][0].id;
    assert!(know(&rt, |t| t.open.get(&id) == Some(&Open::Clients)));
}

/// Touches a filter, which may have to be swiped into view.
fn choose(rt: &mut rune::Runtime<Deck>, name: &str) {
    let key = key(rt, 0, name);
    testing::reach(rt, &key)
}

#[test]
fn devices_are_filtered_by_where_they_are() {
    let mut rt = show(alone(kinds::UNIFI_DEVICES, 14, 12, Unifi::sample()));
    let tv = "unifi-device-02:Living room TV";
    let printer = "unifi-device-02:Printer";
    assert!(has(&rt, 0, tv));
    choose(&mut rt, "unifi-filter-cable");
    assert!(!has(&rt, 0, tv) && has(&rt, 0, printer));
    choose(&mut rt, "unifi-filter-wifi-Margo Guests");
    assert!(has(&rt, 0, "unifi-device-02:Tablet") && !has(&rt, 0, printer));
    choose(&mut rt, "unifi-filter-blocked");
    assert!(has(&rt, 0, "unifi-device-02:Old laptop") && !has(&rt, 0, tv));
    // Once nothing is blocked, everything is listed again.
    rt.state
        .links
        .lock()
        .unwrap()
        .unifi
        .receive(&json!({"blocked":[]}));
    rt.invalidate();
    rt.frame(0.016);
    assert!(has(&rt, 0, tv));
}

#[test]
fn a_device_is_blocked_and_allowed_again() {
    let mut rt = show(alone(kinds::UNIFI_DEVICES, 12, 12, Unifi::sample()));
    let mac = "02:Living room TV";
    tap(&mut rt, 0, "unifi-device-02:Living room TV");
    tap(&mut rt, 0, "unifi-block");
    assert!(orders(&rt).is_empty(), "first it asks for how long");
    tap(&mut rt, 0, "unifi-block-hour");
    let order = last(&rt);
    assert_eq!((&order["op"], &order["id"]), (&"block".into(), &mac.into()));
    let until = know(&rt, |t| t.kept.blocks[0].until.unwrap() - now());
    assert!((3_590..=3_600).contains(&until));
    assert!(!has(&rt, 0, "unifi-block"));
    tap(&mut rt, 0, "unifi-allow");
    assert_eq!(last(&rt)["op"], "allow");
    assert!(know(&rt, |t| !t.is_blocked(mac)));
}

#[test]
fn disconnecting_needs_a_hold_and_wifi() {
    let mut rt = show(alone(kinds::UNIFI_DEVICES, 12, 12, Unifi::sample()));
    tap(&mut rt, 0, "unifi-device-02:Phone of Ida");
    tap(&mut rt, 0, "unifi-kick");
    assert!(orders(&rt).is_empty());
    hold(&mut rt, 0, "unifi-kick");
    assert_eq!(last(&rt)["op"], "kick");
    tap(&mut rt, 0, "sheet-back");
    tap(&mut rt, 0, "unifi-device-02:Driveway camera");
    assert!(has(&rt, 0, "unifi-block") && !has(&rt, 0, "unifi-kick"));
}

#[test]
fn some_devices_cannot_be_blocked() {
    // Margo would lock itself out.
    let mut rt = show(alone(kinds::UNIFI_DEVICES, 12, 12, Unifi::sample()));
    tap(&mut rt, 0, "unifi-device-02:Desk computer");
    assert!(!has(&rt, 0, "unifi-block"));
    // A console that does not tell more still lists them.
    let mut t = Unifi::sample();
    t.traffic = Default::default();
    t.none = ["traffic".to_owned()].into();
    let mut rt = show(alone(kinds::UNIFI_DEVICES, 12, 12, t));
    assert!(has(&rt, 0, "unifi-filter-wifi-") && has(&rt, 0, "unifi-filter-cable"));
    tap(&mut rt, 0, "unifi-device-02:Tablet");
    assert!(!has(&rt, 0, "unifi-block") && !has(&rt, 0, "unifi-kick"));
}

#[test]
fn a_port_lists_the_machines_behind_it() {
    let mut rt = run(homelab);
    let machine = "unifi-device-bc:24:11:00:00:01";
    let id = rt.state.layouts[0][0].id;
    let open = |rt: &rune::Runtime<Deck>| know(rt, |t| t.open.get(&id).cloned());
    tap(&mut rt, 0, "unifi-port-3");
    tap(&mut rt, 0, machine);
    tap(&mut rt, 0, "unifi-block");
    // Each step leads back to the one before.
    tap(&mut rt, 0, "sheet-back");
    assert!(matches!(open(&rt), Some(Open::Device(_))));
    tap(&mut rt, 0, "sheet-back");
    assert_eq!(open(&rt), Some(Open::Port(3)));
    assert!(has(&rt, 0, machine));
    tap(&mut rt, 0, "sheet-back");
    assert_eq!(open(&rt), None);
}

#[test]
fn everybody_can_be_reached_in_a_small_widget() {
    let [w, h, ..] = layout::base_limits(kinds::UNIFI_HOME);
    let t = crowd();
    let macs: Vec<_> = t.kept.people.iter().map(|p| p.mac.clone()).collect();
    let mut rt = show(alone(kinds::UNIFI_HOME, w, h, t));
    let mut met = std::collections::HashSet::new();
    for _ in 0..macs.len() {
        let seen = |mac: &&String| has(&rt, 0, &format!("unifi-person-{mac}"));
        met.extend(macs.iter().filter(seen).cloned());
        tap(&mut rt, 0, "unifi-more")
    }
    assert_eq!(met.len(), macs.len());
}

#[test]
fn a_new_code_is_waited_for() {
    let mut rt = run(|s| {
        let [w, _, _, h] = layout::base_limits(kinds::UNIFI_GUEST);
        *s = alone(kinds::UNIFI_GUEST, w, h, Unifi::sample())
    });
    tap(&mut rt, 0, "unifi-code");
    tap(&mut rt, 0, "unifi-time-60");
    assert!(!has(&rt, 0, "unifi-code"));
    let hear =
        |rt: &rune::Runtime<Deck>, v: Value| rt.state.links.lock().unwrap().unifi.receive(&v);
    hear(&rt, json!({"note":"No"}));
    assert!(know(&rt, |t| t.making.is_none()));
}
