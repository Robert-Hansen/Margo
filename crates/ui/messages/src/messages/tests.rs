use super::*;
use rune::el;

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

fn has(rt: &rune::Runtime<Deck>, name: &str) -> bool {
    rt.find(&key(rt, name)).is_some()
}

fn tap(rt: &mut rune::Runtime<Deck>, name: &str) {
    let key = key(rt, name);
    testing::tap(rt, &key)
}

fn count(rt: &rune::Runtime<Deck>) -> usize {
    rt.state.messages.lock().unwrap().list().len()
}

#[test]
fn every_size_and_state_draws() {
    for scene in [whole, quiet, small, long, empty, off, refused, missing] {
        for (w, h) in [
            (7, 5),
            (7, 12),
            (12, 6),
            (18, 12),
            (20, 5),
            (30, 9),
            (48, 12),
        ] {
            show(|s| {
                scene(s);
                let r = &mut s.layouts[0];
                r.truncate(1);
                (r[0].w, r[0].h) = (w, h)
            });
        }
    }
}

#[test]
fn a_touch_opens_a_message_and_leads_back() {
    let mut rt = show(|s| with(s, Messages::sample(), &[[0, 0, 11, 12]]));
    tap(&mut rt, "messages-open-2");
    assert!(has(&rt, "messages-done") && !has(&rt, "messages-open-1"));
    assert_eq!(rt.state.messages.lock().unwrap().fresh(), 2);
    tap(&mut rt, "sheet-back");
    assert!(has(&rt, "messages-open-1"));
}

#[test]
fn done_takes_one_message_away_and_not_the_next() {
    let mut rt = show(whole);
    tap(&mut rt, "messages-done");
    tap(&mut rt, "messages-done");
    assert_eq!(count(&rt), 2);
    std::thread::sleep(CALM);
    tap(&mut rt, "messages-done");
    assert_eq!(count(&rt), 1);
}

#[test]
fn quiet_goes_on_and_off_with_the_same_button() {
    let mut rt = show(whole);
    let quiet = |rt: &rune::Runtime<Deck>| rt.state.messages.lock().unwrap().quiet().is_some();
    tap(&mut rt, "messages-quiet");
    assert!(quiet(&rt));
    tap(&mut rt, "messages-quiet");
    assert!(!quiet(&rt));
}

#[test]
fn quiet_can_end_without_any_message() {
    for w in [11, 48] {
        let rt = show(|s| {
            let mut m = Messages::sample();
            m.clear();
            m.hush();
            with(s, m, &[[0, 0, w, 12]])
        });
        assert!(has(&rt, "messages-quiet"));
    }
}

#[test]
fn it_reads_only_after_somebody_turned_it_on() {
    let mut rt = show(off);
    let on = |s: &Deck| s.layouts[0].iter().any(|r| enabled(s, r.id));
    // Those of another widget are gone too, once none is on.
    *rt.state.messages.lock().unwrap() = Messages::sample();
    watch(&rt.state);
    assert_eq!((count(&rt), on(&rt.state)), (0, false));
    rt.state.messages.lock().unwrap().reach = Reach::Unknown;
    rt.frame(0.);
    tap(&mut rt, "messages-on");
    assert!(on(&rt.state));
}

#[test]
fn who_only_watches_sees_none() {
    let rt = show(|s| {
        whole(s);
        s.access.viewer = true;
        watch(s)
    });
    assert_eq!(count(&rt), 0);
}

#[test]
fn the_editor_shows_only_made_up_messages() {
    let mut s = init();
    let mut m = Messages::sample();
    m.clear();
    m.arrive("Secret", "Mail", "Nobody else should read this");
    let real = m.list()[0].id;
    with(&mut s, m, &[[0, 0, 48, 12]]);
    let view = |s: &Deck, _: &mut rune::Cx<Deck>| draw(s, s.layouts[0][0], 1280., 360., true);
    let mut rt = rune::Runtime::new(s, view, (1280., 360.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(has(&rt, "message-3") && !has(&rt, &format!("message-{real}")));
}

#[test]
fn nothing_of_a_text_is_lost() {
    let long = format!("Look at https://example.com/{} now\nBye", "a/".repeat(300));
    let lines = wrap(&long, 30., 500.);
    assert!(lines.len() > 3 && lines.iter().all(|l| pen::width(l, 30.) <= 500.));
    let plain = |t: &str| t.split_whitespace().collect::<String>();
    assert_eq!(plain(&lines.concat()), plain(&long));
    assert_eq!(lines.last().unwrap(), "Bye");
}
