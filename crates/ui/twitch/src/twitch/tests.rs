use super::*;
use used::Service;

const KINDS: std::ops::RangeInclusive<usize> = kinds::TWITCH_LIVE..=kinds::TWITCH_RAID;

/// The widgets of the first screen, or the page to write on.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    if let Some(page) = screen(s, w, h) {
        return page;
    }
    let widgets = s.layouts[0].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    el().size(w, h).children(widgets)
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

/// The key of something in a widget of the open screen.
fn key(rt: &rune::Runtime<Deck>, widget: usize, name: &str) -> String {
    format!("{name}-{}", rt.state.layouts[0][widget].id)
}

fn orders(rt: &rune::Runtime<Deck>) -> Vec<Value> {
    rt.state.links.lock().unwrap().orders.clone()
}

fn ops(rt: &rune::Runtime<Deck>) -> Vec<String> {
    let all = orders(rt);
    let op = |o: &Value| o["op"].as_str().unwrap().to_owned();
    all.iter().map(op).collect()
}

fn tap(rt: &mut rune::Runtime<Deck>, widget: usize, name: &str) {
    let key = key(rt, widget, name);
    testing::tap(rt, &key)
}

/// One Twitch widget alone on the screen.
fn alone(kind: usize, w: i32, h: i32, t: Twitch) -> Deck {
    let mut s = init();
    let mut hub = links::Hub::default();
    hub.used.add(Service::Twitch);
    hub.loaded = true;
    hub.twitch = t;
    *s.links.lock().unwrap() = hub;
    s.layouts[0] = vec![layout::placed(kind, 0, 0, w, h)];
    s
}

fn empty() -> Twitch {
    let me = Twitch::sample().me;
    Twitch {
        state: "ready".into(),
        me,
        ..Default::default()
    }
}

#[test]
fn every_size_and_state_draws() {
    let mut busy = Twitch::sample();
    let long = "a very long message that goes on and on without any end in sight ".repeat(7);
    for line in busy.chats.values_mut().flatten() {
        line.name = "a_name_of_twenty_five_let".into();
        line.text = long.clone()
    }
    for c in &mut busy.live.as_mut().unwrap().all {
        c.name = "A name of twenty five let".into();
        c.viewers = 1_234_567
    }
    let mut stopped = Twitch::sample();
    stopped.mine.as_mut().unwrap().since = None;
    let mut away = Twitch::sample();
    away.state = "lost".into();
    let states = [
        Twitch::default(),
        empty(),
        Twitch::sample(),
        Twitch::sample_prediction(),
        busy,
        stopped,
        away,
    ];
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
fn a_question_is_asked_and_ended_with_two_taps() {
    let mut rt = run(waiting);
    tap(&mut rt, 0, "twitch-question-0");
    let asked = orders(&rt).pop().unwrap();
    assert_eq!(asked["op"], "poll");
    assert_eq!(asked["answers"].as_array().unwrap().len(), 2);
    let mut rt = run(streaming);
    tap(&mut rt, 2, "twitch-end");
    assert!(ops(&rt).is_empty());
    tap(&mut rt, 2, "twitch-end");
    assert_eq!(ops(&rt), ["end-poll"]);
}

#[test]
fn ads_need_a_second_tap() {
    let mut rt = run(streaming);
    tap(&mut rt, 3, "twitch-ad");
    assert!(ops(&rt).is_empty());
    tap(&mut rt, 3, "twitch-ad");
    tap(&mut rt, 3, "twitch-snooze");
    tap(&mut rt, 0, "twitch-clip");
    tap(&mut rt, 0, "twitch-marker");
    assert_eq!(ops(&rt), ["ad", "snooze", "clip", "marker"]);
}

#[test]
fn whoever_was_right_needs_a_second_tap() {
    let mut rt = run(touched);
    tap(&mut rt, 1, "twitch-right-yes");
    // Another button starts from the first tap again.
    tap(&mut rt, 1, "twitch-right-no");
    assert!(ops(&rt).is_empty());
    tap(&mut rt, 1, "twitch-right-no");
    let last = orders(&rt).pop().unwrap();
    assert_eq!(
        (&last["op"], &last["choice"]),
        (&"resolve".into(), &"no".into())
    );
}

#[test]
fn viewers_leave_only_after_a_hold() {
    let mut rt = run(touched);
    let send = key(&rt, 2, "twitch-send");
    testing::tap(&mut rt, &send);
    assert!(ops(&rt).is_empty());
    tap(&mut rt, 2, "twitch-back");
    assert!(rt.find(&send).is_none());
    tap(&mut rt, 2, "twitch-raid-otto");
    testing::hold(&mut rt, &send);
    let last = orders(&rt).pop().unwrap();
    assert_eq!(
        (&last["op"], &last["channel"]),
        (&"raid".into(), &"otto".into())
    );
}

#[test]
fn a_message_can_be_answered_and_taken_away() {
    let mut rt = run(streaming);
    tap(&mut rt, 1, "twitch-line-4");
    tap(&mut rt, 1, "twitch-delete");
    assert_eq!(orders(&rt).pop().unwrap()["message"], "4");
    tap(&mut rt, 1, "twitch-line-5");
    tap(&mut rt, 1, "twitch-timeout");
    assert_eq!(orders(&rt).pop().unwrap()["user"], "Tobi");
    tap(&mut rt, 1, "twitch-line-5");
    tap(&mut rt, 1, "twitch-reply");
    let typing = rt.state.links.lock().unwrap().twitch.typing.clone();
    assert_eq!(typing.unwrap().reply.unwrap().0, "5");
}

#[test]
fn only_the_own_chat_can_be_tidied() {
    let mut rt = run(watching);
    let line = key(&rt, 1, "twitch-line-7");
    assert!(rt.find(&line).is_none());
    tap(&mut rt, 1, "twitch-say-0");
    let last = orders(&rt).pop().unwrap();
    assert_eq!(
        (&last["op"], &last["channel"]),
        (&"say".into(), &"bramble".into())
    );
}

#[test]
fn writing_covers_the_screen_until_it_is_sent() {
    let mut rt = run(watching);
    tap(&mut rt, 1, "twitch-write");
    assert!(rt.find("twitch-write-close").is_some());
    testing::tap(&mut rt, "key-digits");
    testing::tap(&mut rt, "twitch-write-close");
    assert!(rt.find("twitch-write-close").is_none() && ops(&rt).is_empty());
}

#[test]
fn who_only_watches_can_press_nothing() {
    for scene in [streaming, touched, waiting] {
        let mut s = init();
        scene(&mut s);
        s.access.viewer = true;
        let rt = show(s);
        for (i, name) in [
            (0, "twitch-clip"),
            (1, "twitch-write"),
            (2, "twitch-end"),
            (3, "twitch-ad"),
            (1, "twitch-right-yes"),
            (2, "twitch-send"),
            (0, "twitch-question-0"),
        ] {
            if i < rt.state.layouts[0].len() {
                assert!(rt.find(&key(&rt, i, name)).is_none(), "{name}");
            }
        }
    }
}
