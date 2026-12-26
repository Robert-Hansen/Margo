use crate::*;
use margo_app::links::*;
use used::Service;

fn run(edit: impl Fn(&mut Hub)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    edit(&mut s.links.lock().unwrap());
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

#[test]
fn taps_reach_the_hub() {
    let mut rt = run(|_| {});
    testing::tap(&mut rt, "obs-stream");
    assert!(rt.state.links.lock().unwrap().sure.is_some());
    testing::tap(&mut rt, "light-Bedroom");
    assert!(rt.state.links.lock().unwrap().lamps.rows[1].on);
}

#[test]
fn a_tap_looks_again() {
    let mut rt = run(|hub| {
        hub.studio.state = "stopped".into();
        hub.lamps.state = "stopped".into();
        hub.open = [true; 2];
    });
    testing::tap(&mut rt, &format!("again-{OBS}"));
    testing::tap(&mut rt, &format!("again-{LIGHTS}"));
    let hub = rt.state.links.lock().unwrap();
    assert_eq!(hub.open, [false; 2]);
    assert!(hub.studio.state.is_empty() && hub.lamps.state.is_empty());
}

#[test]
fn every_size_and_state_draws() {
    for state in [
        "", "ready", "password", "closed", "stopped", "setup", "press", "lost",
    ] {
        for (w, h) in [(6, 4), (8, 5), (12, 4), (6, 8), (24, 10)] {
            let mut s = init();
            {
                let mut hub = s.links.lock().unwrap();
                *hub = Hub::sample();
                hub.studio.state = state.into();
                hub.lamps.state = state.into();
                let lamp = hub.lamps.rows[0].clone();
                hub.lamps.rows.resize(40, lamp);
                hub.studio.scenes = (0..30).map(|i| format!("Scene {i}")).collect();
                hub.studio.scene = Some("Scene 29".into());
            }
            s.layouts[0] = vec![
                layout::placed(OBS, 0, 0, w, h),
                layout::placed(LIGHTS, 24, 0, w, h),
            ];
            let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
            rt.frame(0.);
            if state == "ready" && h >= 5 {
                assert!(rt.find("obs-scene-Scene 29").is_some(), "{w}x{h}");
            }
        }
    }
}

/// OBS, Discord and lights on a screen, and nothing added yet.
fn with_widgets() -> Deck {
    let mut s = init();
    s.active = true;
    s.links.lock().unwrap().loaded = true;
    s.layouts[0] = vec![
        layout::placed(OBS, 0, 0, 10, 6),
        layout::placed(LIGHTS, 10, 0, 10, 6),
        layout::placed(voice::KIND, 20, 0, 10, 6),
    ];
    s
}

fn add(s: &Deck, service: Service) {
    assert!(s.links.lock().unwrap().used.add(service))
}

#[test]
fn the_page_alone_starts_nothing() {
    let mut s = with_widgets();
    s.layouts[0].clear();
    assert_eq!(needs(&s, true), [false; 3]);
}

#[test]
fn a_widget_alone_starts_nothing() {
    let s = with_widgets();
    assert_eq!(needs(&s, false), [false; 3]);
    add(&s, Service::Obs);
    assert_eq!(needs(&s, false), [true, false, false]);
    add(&s, Service::Hue);
    add(&s, Service::Discord);
    assert_eq!(needs(&s, false), [true; 3]);
}

#[test]
fn the_page_shows_how_used_services_do() {
    let mut s = with_widgets();
    s.layouts[0].clear();
    add(&s, Service::Obs);
    assert_eq!(needs(&s, false), [false; 3]);
    assert_eq!(needs(&s, true), [true, false, false]);
}

#[test]
fn a_paused_service_rests() {
    let s = with_widgets();
    add(&s, Service::Obs);
    assert!(s.links.lock().unwrap().used.switch(Service::Obs, false));
    assert_eq!(needs(&s, true), [false; 3]);
    let rest = connections::rest(&s, OBS);
    assert_eq!(rest, Some(connections::Rest::Paused));
}

#[test]
fn an_old_setup_goes_on() {
    let s = with_widgets();
    s.work.set_calendar("https://example.com/a.ics");
    let used = before(&s, "127.0.0.1:4455");
    for service in [Service::Obs, Service::Discord, Service::Calendar] {
        assert!(used.on(service), "{service:?}");
    }
    assert!(used.lights_on() && !used.has(Service::Music));
    let mut s = with_widgets();
    s.layouts[0].clear();
    assert!(before(&s, "").all().is_empty() && !before(&s, "").lights_on());
}

#[test]
fn other_profiles_count_too() {
    let folder = std::env::temp_dir().join(format!("margo-links-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("profiles/7")).unwrap();
    let root = folder.clone();
    std::thread::spawn(move || {
        profiles::ROOT.with(|r| r.set(root).unwrap());
        let mut other = init_profile(7);
        other.layouts = with_widgets().layouts;
        save(&mut other);
        assert!(profiles::file(7, "layout.bin").exists());
        let mut s = init();
        s.layouts = vec![vec![]];
        assert!(!before(&s, "").lights_on());
        s.profiles.book.profiles.push(profiles::Profile {
            id: 7,
            name: "Work".into(),
            key: (0, 0),
        });
        let used = before(&s, "");
        assert!(used.on(Service::Discord) && used.lights_on());
    })
    .join()
    .unwrap();
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn removing_one_leaves_discord_alone() {
    let mut s = init();
    s.active = true;
    add(&s, Service::Obs);
    s.links.lock().unwrap().remove(Service::Obs);
    assert_eq!(needs(&s, true), [false; 3]);
    add(&s, Service::Discord);
    s.links.lock().unwrap().remove(Service::Discord);
    s.links.lock().unwrap().forget_discord = false;
    assert_eq!(needs(&s, true), [false, false, true]);
}
