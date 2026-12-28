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
    let mut sending = Twitch::sample();
    sending.target = Some("otto".into());
    let mut leaving = Twitch::sample();
    leaving.raid = Some(Raid {
        name: "A name of twenty five let".into(),
        at: now() + 80,
    });
    let states = [
        sending,
        leaving,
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
    tap(&mut rt, 1, "twitch-line-7");
    for own in ["twitch-delete", "twitch-timeout"] {
        assert!(rt.find(&key(&rt, 1, own)).is_none())
    }
    for all in ["twitch-reply", "twitch-person"] {
        assert!(rt.find(&key(&rt, 1, all)).is_some())
    }
    tap(&mut rt, 1, "twitch-held-close");
    tap(&mut rt, 1, "twitch-pick");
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
    tap(&mut rt, 1, "twitch-pick");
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
            (1, "twitch-pick"),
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

/// Somebody who follows many live channels.
fn crowd(count: usize) -> Twitch {
    let mut t = Twitch::sample();
    let live = t.live.as_mut().unwrap();
    let first = live.all[0].clone();
    live.all = (0..count)
        .map(|i| Channel {
            id: format!("c{i}"),
            login: format!("c{i}"),
            name: format!("Streamer {i}"),
            ..first.clone()
        })
        .collect();
    t
}

#[test]
fn a_finger_scrolls_to_more_live_channels() {
    let [w, h, most_w, most_h] = layout::base_limits(kinds::TWITCH_LIVE);
    for (w, h) in [(w, h), (12, 5), (most_w, h), (w, most_h)] {
        let mut rt = show(alone(kinds::TWITCH_LIVE, w, h, crowd(60)));
        let first = key(&rt, 0, "twitch-live-c0");
        let (x, y) = rt.find(&first).unwrap();
        rt.touch(1, rune::TouchPhase::Started, x, y, 0.);
        for i in 1..=10 {
            rt.touch(
                1,
                rune::TouchPhase::Moved,
                x,
                y - i as f32 * 6.,
                i as f64 * 0.016,
            );
            rt.frame(0.016);
        }
        rt.touch(1, rune::TouchPhase::Ended, x, y - 60., 0.2);
        rt.frame(0.016);
        let moved = rt.find(&first).map_or(f32::MIN, |at| at.1);
        assert!(moved < y - 30., "{w} x {h}: {y} to {moved}");
    }
}

#[test]
fn the_smallest_raid_can_be_sent_and_stopped() {
    let [w, h, ..] = layout::base_limits(kinds::TWITCH_RAID);
    let mut rt = show(alone(kinds::TWITCH_RAID, w, h, Twitch::sample()));
    tap(&mut rt, 0, "twitch-raid-pixelfern");
    let send = key(&rt, 0, "twitch-send");
    testing::hold(&mut rt, &send);
    assert_eq!(ops(&rt), ["raid"]);
    let mut t = Twitch::sample();
    t.raid = Some(Raid {
        name: "Otto".into(),
        at: now() + 80,
    });
    let mut rt = show(alone(kinds::TWITCH_RAID, w, h, t));
    tap(&mut rt, 0, "twitch-stay");
    assert_eq!(ops(&rt), ["stay"]);
}

#[test]
fn a_raid_can_go_to_the_last_channel() {
    let mut rt = show(alone(kinds::TWITCH_RAID, 16, 12, crowd(30)));
    let last = key(&rt, 0, "twitch-raid-c29");
    testing::reach(&mut rt, &last);
    let target = rt.state.links.lock().unwrap().twitch.target.clone();
    assert_eq!(target.as_deref(), Some("c29"));
}

/// A chat with more messages than fit.
fn long_chat() -> Twitch {
    let mut t = Twitch::sample();
    let lines = t.chats.get_mut("bramble").unwrap();
    let first = lines[0].clone();
    let line = |i| Line {
        id: format!("m{i}"),
        ..first.clone()
    };
    *lines = (0..80).map(line).collect();
    t
}

fn frames(rt: &mut rune::Runtime<Deck>) {
    for _ in 0..40 {
        rt.frame(0.016);
    }
}

/// A message comes in from Twitch.
fn say(rt: &mut rune::Runtime<Deck>, id: &str, user: &str) {
    let line = json!({"id":id,"user":user,"name":"pip","text":"hi"});
    let v = json!({"chat":{"channel":"bramble","line":line}});
    rt.update(move |s, _| s.links.lock().unwrap().twitch.receive(&v));
    frames(rt)
}

#[test]
fn a_chat_scrolls_and_goes_back_to_the_newest() {
    let s = alone(kinds::TWITCH_CHAT, 16, 12, long_chat());
    let id = s.layouts[0][0].id;
    s.work.set(id, "bramble".into(), 0);
    let mut rt = show(s);
    frames(&mut rt);
    let line = |id: &str| format!("twitch-line-{id}");
    let shown = |rt: &rune::Runtime<Deck>, id: &str| {
        let at = rt.find(&key(rt, 0, &line(id)));
        at.is_some_and(|(_, y)| (100. ..720.).contains(&y))
    };
    let newer = |rt: &rune::Runtime<Deck>| {
        let hub = rt.state.links.lock().unwrap();
        hub.twitch.newer(id, "bramble")
    };
    assert!(shown(&rt, "m79") && !shown(&rt, "m20"));
    say(&mut rt, "n0", "7");
    assert!(shown(&rt, "n0"), "it follows");
    assert_eq!(newer(&rt), None);
    let old = key(&rt, 0, &line("m20"));
    rt.update(move |_, tx| tx.scroll_into_view(old));
    frames(&mut rt);
    assert_eq!(newer(&rt), Some(0));
    say(&mut rt, "n1", "7");
    assert!(shown(&rt, "m20") && !shown(&rt, "n1"), "it waits");
    assert_eq!(newer(&rt), Some(1));
    tap(&mut rt, 0, "twitch-newest");
    frames(&mut rt);
    assert!(shown(&rt, "n1"));
    assert_eq!(newer(&rt), None);
}

#[test]
fn a_chat_changes_to_somebody_else() {
    let [least, ..] = layout::base_limits(kinds::TWITCH_CHAT);
    for (w, h) in [(least, 6), (16, 12), (32, 12)] {
        let s = alone(kinds::TWITCH_CHAT, w, h, crowd(30));
        let id = s.layouts[0][0].id;
        let mut kept = Kept::read("bramble");
        kept.messages = vec!["Mine".into()];
        s.work.set(id, kept.saved(), 0);
        let mut rt = show(s);
        let kept = |rt: &rune::Runtime<Deck>| Kept::read(&rt.state.work.config(id).unwrap().0);
        tap(&mut rt, 0, "twitch-whose");
        tap(&mut rt, 0, "twitch-whose-close");
        assert_eq!(kept(&rt).channel, "bramble");
        tap(&mut rt, 0, "twitch-whose");
        let last = key(&rt, 0, "twitch-whose-is-c29");
        testing::reach(&mut rt, &last);
        assert_eq!(kept(&rt).channel, "c29");
        assert_eq!(kept(&rt).messages, ["Mine"]);
        assert!(rt.find(&last).is_none(), "the chat is back");
        // The person's own chat has no name in the settings.
        tap(&mut rt, 0, "twitch-whose");
        let own = rt.state.links.lock().unwrap().twitch.me.login.clone();
        let own = key(&rt, 0, &format!("twitch-whose-is-{own}"));
        testing::reach(&mut rt, &own);
        assert_eq!(kept(&rt).channel, "");
    }
}

#[test]
fn a_chat_shows_a_timeout_and_a_ban() {
    let s = alone(kinds::TWITCH_CHAT, 16, 12, long_chat());
    let id = s.layouts[0][0].id;
    s.work.set(id, "bramble".into(), 0);
    let me = s.links.lock().unwrap().twitch.me.id.clone();
    let mut rt = show(s);
    let bar = |rt: &mut rune::Runtime<Deck>, how: &str| {
        let v = json!({"barred":{"channel":"bramble","how":how}});
        rt.update(move |s, _| s.links.lock().unwrap().twitch.receive(&v));
        frames(rt)
    };
    let has = |rt: &rune::Runtime<Deck>, name: &str| rt.find(&key(rt, 0, name)).is_some();
    bar(&mut rt, "timeout");
    assert!(has(&rt, "twitch-timed-out") && has(&rt, "twitch-pick"));
    // A new connection does not end it, a message of the person does.
    bar(&mut rt, "open");
    assert!(has(&rt, "twitch-timed-out"));
    say(&mut rt, "n0", &me);
    assert!(!has(&rt, "twitch-timed-out"));
    bar(&mut rt, "timeout");
    tap(&mut rt, 0, "twitch-timed-out");
    assert!(!has(&rt, "twitch-timed-out"));
    bar(&mut rt, "banned");
    bar(&mut rt, "timeout");
    assert!(!has(&rt, "twitch-pick") && !has(&rt, "twitch-timed-out"));
    bar(&mut rt, "open");
    assert!(has(&rt, "twitch-pick"));
}

#[test]
fn a_chat_offers_the_messages_of_its_person() {
    let [w, h, most_w, most_h] = layout::base_limits(kinds::TWITCH_CHAT);
    for (w, h) in [(w, 6), (w, most_h), (most_w, 5), (most_w, most_h)] {
        let s = alone(kinds::TWITCH_CHAT, w, h, Twitch::sample());
        let id = s.layouts[0][0].id;
        let mut kept = Kept::read("bramble");
        kept.messages = (0..KEPT).map(|i| format!("Message {i}")).collect();
        kept.messages[3] = "a long one ".repeat(18).trim().into();
        s.work.set(id, kept.saved(), 0);
        let mut rt = show(s);
        assert!(rt.find(&key(&rt, 0, "twitch-say-0")).is_none());
        tap(&mut rt, 0, "twitch-pick");
        tap(&mut rt, 0, "twitch-pick-close");
        assert!(ops(&rt).is_empty());
        tap(&mut rt, 0, "twitch-pick");
        let last = key(&rt, 0, "twitch-say-29");
        testing::reach(&mut rt, &last);
        let sent = orders(&rt).pop().unwrap();
        assert_eq!(
            (&sent["text"], &sent["channel"]),
            (&"Message 29".into(), &"bramble".into())
        );
        assert!(rt.find(&last).is_none(), "the chat is back");
    }
    assert!(h < 6);
}

#[test]
fn messages_are_added_and_removed_in_the_settings() {
    let view = |s: &Deck, _: &mut rune::Cx<Deck>| {
        let rows = settings(s, s.layouts[0][0], &controls::kit(false));
        col().size(1200., 1400.).children(rows)
    };
    let mut s = alone(kinds::TWITCH_CHAT, 16, 12, Twitch::sample());
    let id = s.layouts[0][0].id;
    s.work.set(id, "nova".into(), 0);
    s.question.message = rune::TextEdit::new("Drink some water!");
    let mut rt = rune::Runtime::new(s, view, (1200., 1400.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "twitch-message-add");
    testing::tap(&mut rt, "twitch-forget-GG");
    let kept = Kept::read(&rt.state.work.config(id).unwrap().0);
    assert_eq!(kept.goes_on, None);
    testing::tap(&mut rt, "twitch-away/segment1");
    let kept = Kept::read(&rt.state.work.config(id).unwrap().0);
    assert_eq!(kept.channel, "nova");
    assert_eq!(kept.goes_on, Some(true));
    assert_eq!(kept.messages.last().unwrap(), "Drink some water!");
    assert!(!kept.messages.contains(&"GG".into()));
    assert!(rt.state.question.message.text.is_empty());
}

#[test]
fn what_was_written_stays_until_it_can_be_sent() {
    let mut s = alone(kinds::TWITCH_CHAT, 12, 12, Twitch::sample());
    {
        let mut hub = s.links.lock().unwrap();
        hub.twitch.state = "lost".into();
        hub.twitch.typing = Some(Typing {
            text: "Hello".into(),
            ..Default::default()
        });
    }
    write::press(&mut s, keyboard::Key::Done);
    let sent = |s: &Deck| s.links.lock().unwrap().orders.len();
    assert_eq!(sent(&s), 0);
    assert!(s.links.lock().unwrap().twitch.typing.is_some());
    s.links.lock().unwrap().twitch.state = "ready".into();
    write::press(&mut s, keyboard::Key::Done);
    assert_eq!(sent(&s), 1);
    assert!(s.links.lock().unwrap().twitch.typing.is_none());
}
