use crate::*;
use attempt::{Step, View};
use margo_app::connections::*;

fn window(s: Deck) -> rune::Runtime<Deck> {
    let mut rt = rune::Runtime::new(s, view, (1200., 900.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.1);
    rt
}

/// Somebody who added these and has the page open, with the overlay on.
fn using(services: &[Service]) -> Deck {
    let mut s = init();
    s.active = true;
    {
        let mut hub = s.links.lock().unwrap();
        *hub = links::Hub {
            loaded: true,
            ..Default::default()
        };
        for service in services {
            assert!(hub.used.add(*service));
        }
    }
    show(&mut s);
    s
}

fn hub(rt: &rune::Runtime<Deck>) -> std::sync::MutexGuard<'_, links::Hub> {
    rt.state.links.lock().unwrap()
}

fn says(rt: &mut rune::Runtime<Deck>, text: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| e.text.is_some_and(|t| t.contains(text)))
}

/// The spoken name of a control.
fn name(rt: &mut rune::Runtime<Deck>, key: &str) -> Option<String> {
    let mut all = rt.elements().into_iter();
    all.find(|e| e.key.as_deref() == Some(key))?.label
}

fn typed(text: &str) -> rune::TextEdit {
    rune::TextEdit::new(text)
}

#[test]
fn widgets_that_are_not_set_up_lead_here() {
    for (kind, service) in [
        (links::OBS, Some(Service::Obs)),
        (links::LIGHTS, None),
        (calendar::KIND, Some(Service::Calendar)),
        (voice::KIND, Some(Service::Discord)),
    ] {
        let mut s = using(&[]);
        s.layouts[0] = vec![layout::placed(kind, 0, 0, 10, 6)];
        s.panel = 2;
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        testing::tap(&mut rt, &format!("set-up-{kind}"));
        assert_eq!(rt.state.panel, CONNECTIONS, "{kind}");
        if let Some(service) = service {
            assert_eq!(hub(&rt).view, View::Setup(service))
        } else {
            // Which lights they have is for them to say.
            let form = &rt.state.link_form;
            assert!(form.picking && found(&form.query.text) == [Service::Hue, Service::Home])
        }
    }
}

#[test]
fn widget_settings_lead_here() {
    for kind in [links::OBS, links::LIGHTS, calendar::KIND, voice::KIND] {
        let mut s = init();
        s.layouts[0] = vec![layout::placed(kind, 0, 0, 14, 8)];
        s.panel = 2;
        layout::select(&mut s, 0);
        let mut rt = window(s);
        testing::tap(&mut rt, "open-connections");
        assert_eq!(rt.state.panel, CONNECTIONS, "{kind}");
    }
}

#[test]
fn only_added_services_show() {
    let rt = window(using(&[Service::Obs, Service::Calendar]));
    assert!(rt.find("connection-obs").is_some() && rt.find("connection-calendar").is_some());
    assert!(rt.find("connection-discord").is_none() && rt.find("passing").is_none());
}

#[test]
fn trouble_comes_first() {
    let s = using(&[Service::Discord, Service::Obs]);
    {
        let mut hub = s.links.lock().unwrap();
        hub.discord = "ready";
        hub.studio.state = "password".into();
    }
    let mut rt = window(s);
    let (obs, discord) = (rt.find("connection-obs"), rt.find("connection-discord"));
    assert!(obs.unwrap().1 < discord.unwrap().1);
    assert_eq!(name(&mut rt, "fix-obs").unwrap(), "Enter password");
    assert!(rt.find("change-obs").is_none() && rt.find("change-discord").is_some());
    testing::tap(&mut rt, "fix-obs");
    assert_eq!(hub(&rt).view, View::Setup(Service::Obs));
}

#[test]
fn the_switch_pauses() {
    let mut rt = window(using(&[Service::Obs]));
    testing::tap(&mut rt, "use-obs");
    assert!(hub(&rt).used.has(Service::Obs) && !hub(&rt).used.on(Service::Obs));
    rt.frame(0.1);
    assert!(says(&mut rt, "Off") && rt.find("fix-obs").is_none());
}

#[test]
fn music_has_no_switch() {
    let rt = window(using(&[Service::Music, Service::Hue]));
    assert!(rt.find("use-music").is_none() && rt.find("use-hue").is_some());
}

#[test]
fn preferences_count_what_needs_a_hand() {
    let mut s = init();
    connections::scenes::list(&mut s);
    let bad = connections::broken(&s);
    assert!(bad > 0);
    prefs::open(&mut s);
    assert!(window(s).find("prefs-broken").is_some());
    let mut s = init();
    prefs::open(&mut s);
    assert!(window(s).find("prefs-broken").is_none());
}

#[test]
fn the_overlay_can_be_turned_on_here() {
    let mut s = using(&[Service::Discord]);
    s.active = false;
    let mut rt = window(s);
    assert_eq!(name(&mut rt, "fix-discord").unwrap(), "Show widgets");
}

#[test]
fn watching_changes_nothing() {
    for services in [&[][..], &[Service::Obs, Service::Discord]] {
        let mut s = using(services);
        s.access.viewer = true;
        s.links.lock().unwrap().studio.state = "password".into();
        let rt = window(s);
        for key in ["connections-add", "use-obs", "fix-obs", "change-discord"] {
            assert!(rt.find(key).is_none(), "{key}");
        }
    }
}

#[test]
fn the_first_page_invites() {
    let mut rt = window(using(&[]));
    assert!(rt.find("passing").is_some());
    testing::tap(&mut rt, "connections-add");
    rt.frame(0.1);
    assert!(rt.state.link_form.picking && rt.find("pick-discord").is_some());
}

#[test]
fn added_ones_are_marked() {
    let mut s = using(&[Service::Obs, Service::Hue]);
    pick(&mut s, "");
    let mut rt = window(s);
    assert!(says(&mut rt, "Added") && says(&mut rt, "Instead of Philips Hue."));
    testing::tap(&mut rt, "pick-obs");
    rt.frame(0.1);
    assert_eq!(hub(&rt).view, View::Setup(Service::Obs));
    assert!(says(&mut rt, "Change OBS") && !rt.state.link_form.picking);
}

#[test]
fn nothing_found_can_be_cleared() {
    let mut s = using(&[]);
    pick(&mut s, "fridge");
    let mut rt = window(s);
    assert!(says(&mut rt, "fridge") && rt.find("pick-obs").is_none());
    testing::tap(&mut rt, "connections-clear");
    rt.frame(0.1);
    for key in [
        "discord", "calendar", "hue", "music", "obs", "home", "twitch",
    ] {
        assert!(rt.find(&format!("pick-{key}")).is_some(), "{key}");
    }
}

#[test]
fn a_still_page_asks_for_no_pictures() {
    for still in [false, true] {
        let mut s = using(&[]);
        s.chart_settings.still = still;
        assert_eq!(window(s).find("passing-clock").is_none(), still);
    }
}

#[test]
fn connect_waits_for_the_fields() {
    for (service, address, secret, ready) in [
        // OBS may have no password.
        (Service::Obs, "127.0.0.1:4455", "", true),
        (Service::Obs, " ", "x", false),
        (Service::Home, "http://home:8123", "", false),
        (Service::Home, "", "x", false),
        (Service::Home, "http://home:8123", "x", true),
        (Service::Hue, "", "", true),
        (Service::Calendar, "", "", false),
    ] {
        let mut s = using(&[]);
        set_up(&mut s, service);
        s.link_form.address = typed(address);
        s.link_form.secret = typed(secret);
        let mut rt = window(s);
        testing::tap(&mut rt, "connection-connect");
        let contacted = hub(&rt).attempt.is_some();
        assert_eq!(contacted, ready, "{service:?} {address:?} {secret:?}");
    }
}

#[test]
fn a_wrong_password_is_said_at_the_field() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Obs);
    s.link_form.secret = typed("wrong");
    let mut rt = window(s);
    testing::tap(&mut rt, "connection-connect");
    rt.update(|s, _| s.links.lock().unwrap().fail(Fault::Password));
    rt.frame(0.1);
    assert!(says(&mut rt, "OBS refused this password."));
    assert_eq!(rt.state.link_form.address.text, links::HERE);
    assert!(rt.find("connection-problem").is_none());
    // Nothing on the page tells the password to somebody who looks on.
    assert!(!says(&mut rt, "wrong"));
}

#[test]
fn cancel_ends_it() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Hue);
    let mut rt = window(s);
    testing::tap(&mut rt, "connection-connect");
    rt.frame(0.1);
    assert!(rt.find("connection-connect").is_none());
    testing::tap(&mut rt, "connection-cancel");
    assert!(hub(&rt).attempt.is_none() && !hub(&rt).used.lights_on());
}

#[test]
fn leaving_ends_it() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Obs);
    s.link_form.secret = typed("x");
    connect(&mut s, Service::Obs);
    assert!(s.links.lock().unwrap().trying().is_some());
    s.panel = PREFS;
    links::watch(&s, true);
    settle(&mut s);
    let hub = s.links.lock().unwrap();
    assert!(hub.attempt.is_none() && hub.view == View::List);
    assert!(s.link_form.secret.text.is_empty());
}

#[test]
fn success_forgets_what_was_typed() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Calendar);
    s.link_form.address = typed("https://calendar.google.com/secret/basic.ics");
    connect(&mut s, Service::Calendar);
    {
        let (done, wait) = std::sync::mpsc::channel();
        s.links.lock().unwrap().await_calendar(wait);
        done.send(Ok(())).unwrap();
    }
    links::watch(&s, true);
    settle(&mut s);
    assert!(s.links.lock().unwrap().used.on(Service::Calendar));
    assert!(s.link_form.address.text.is_empty());
    // The page names the service, not the secret address, and the display shares it.
    links::watch(&s, true);
    assert_eq!(state(&s, calendar::KIND).1, "calendar.google.com");
    assert_eq!(s.work.clone().calendar(), s.work.calendar());
}

#[test]
fn a_link_to_nothing_contacts_nobody() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Calendar);
    s.link_form.address = typed("nonsense");
    connect(&mut s, Service::Calendar);
    assert_eq!(s.link_form.fault, Some(Fault::Link));
    assert!(s.links.lock().unwrap().attempt.is_none());
    assert!(says(&mut window(s), "Start the link with"));
}

#[test]
fn changing_does_not_ask_for_the_password_again() {
    let s = using(&[Service::Obs]);
    s.links.lock().unwrap().host = "pc:4455".into();
    let mut rt = window(s);
    testing::tap(&mut rt, "change-obs");
    rt.frame(0.1);
    assert_eq!(rt.state.link_form.address.text, "pc:4455");
    assert!(says(&mut rt, "Leave it empty to keep the one you have."));
    testing::tap(&mut rt, "connection-connect");
    assert_eq!(hub(&rt).trying(), Some(Service::Obs));
}

#[test]
fn removing_asks_and_forgets() {
    let mut s = using(&[Service::Hue]);
    let light = |x| layout::placed(links::LIGHTS, x, 0, 10, 6);
    s.layouts[0] = vec![
        light(0),
        light(10),
        layout::placed(links::OBS, 20, 0, 10, 6),
    ];
    s.scenes.scenes[0].on = true;
    s.scenes.scenes[0].lights = Some(20);
    assert_eq!(uses(&s, Service::Hue), (2, 1));
    set_up(&mut s, Service::Hue);
    let mut rt = window(s);
    testing::reach(&mut rt, "connection-remove");
    rt.frame(0.1);
    assert!(says(&mut rt, "2 widgets and 1 scene use it."));
    assert!(hub(&rt).used.has(Service::Hue));
    testing::tap(&mut rt, "connection-forget");
    assert!(!hub(&rt).used.has(Service::Hue) && hub(&rt).view == View::List);
    assert!(!rt.state.link_form.removing);
}

#[test]
fn steps_stay_beside_the_fields() {
    for width in [900., 960., 1040., 1200.] {
        for service in [Service::Obs, Service::Home] {
            let mut s = using(&[]);
            set_up(&mut s, service);
            let mut rt = rune::Runtime::new(s, view, (width, 700.), rune::Env::new(true, 1.));
            rt.frame(0.);
            rt.frame(0.1);
            let [x, y, w, h] = rt.presented("connection-steps").unwrap().0;
            for i in 0..3 {
                let step = rt.presented(&format!("connection-step-{i}")).unwrap().0;
                assert!(
                    step[0] + step[2] <= x + w + 0.5,
                    "{service:?} {width}: {step:?}"
                );
                assert!(
                    step[1] + step[3] <= y + h + 0.5,
                    "{service:?} {width}: {step:?}"
                );
            }
        }
    }
}

#[test]
fn discord_is_removed_only_with_the_overlay() {
    for on in [true, false] {
        let mut s = using(&[Service::Discord]);
        s.active = on;
        set_up(&mut s, Service::Discord);
        let mut rt = window(s);
        assert_eq!(name(&mut rt, "connection-remove").unwrap(), "Remove");
        testing::reach(&mut rt, "connection-remove");
        assert_eq!(rt.state.link_form.removing, on);
        if on {
            testing::reach(&mut rt, "connection-keep");
        }
        // The same goes for connecting, and the button has the name that the steps use.
        assert_eq!(name(&mut rt, "connection-connect").unwrap(), "Connect");
        testing::tap(&mut rt, "connection-connect");
        assert_eq!(hub(&rt).ask_discord, on);
    }
}

#[test]
fn every_error_has_words() {
    use Fault::*;
    let faults = [
        Address,
        Password,
        Token,
        Lost,
        NoBridge,
        Late,
        Closed,
        Denied,
        Overlay,
        Link,
        NotCalendar,
        Part,
        Save,
    ];
    for service in Service::ALL {
        for why in faults {
            let said = problem(of(service), why);
            assert!(said.text.contains(' ') && !said.text.starts_with("connections-"));
            // An error of a field has to stand at one that is there.
            match said.spot {
                Spot::Page => assert!(!said.title.is_empty(), "{service:?} {why:?}"),
                Spot::Address => assert!(of(service).address().is_some()),
                Spot::Secret => assert!(of(service).secret().is_some()),
            }
        }
    }
}

#[test]
fn waiting_for_the_bridge_says_what_to_press() {
    let mut s = using(&[]);
    set_up(&mut s, Service::Hue);
    connect(&mut s, Service::Hue);
    s.links.lock().unwrap().attempt.as_mut().unwrap().step = Step::PressButton;
    assert!(says(&mut window(s), "Now press the button on the bridge"));
}

#[test]
fn the_page_shows_the_code_and_a_safe_way_there() {
    let mut s = init();
    connections::scenes::code(&mut s);
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("connection-code").is_some() && rt.find("connection-open").is_some());
    rt.update(|s, _| s.links.lock().unwrap().twitch.link = "https://example.com/activate".into());
    rt.frame(0.1);
    assert!(rt.find("connection-open").is_none());
}
