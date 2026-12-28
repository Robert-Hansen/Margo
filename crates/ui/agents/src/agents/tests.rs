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

fn asks(rt: &rune::Runtime<Deck>) -> usize {
    rt.state.agents.lock().unwrap().asks.len()
}

#[test]
fn every_size_and_state_draws() {
    let long = |a: &mut Agents| {
        a.asks[0].what = "x".repeat(60_000);
        for s in &mut a.sessions {
            s.name = "A very long name of a folder that somebody made".into()
        }
    };
    let none = |a: &mut Agents| (a.sessions, a.asks) = Default::default();
    let blank = |a: &mut Agents| *a = Agents::default();
    let taken = |a: &mut Agents| a.shut = Some(Shut::Taken);
    let failed = |a: &mut Agents| a.shut = Some(Shut::Failed);
    let states: [&dyn Fn(&mut Agents); 6] = [&long, &none, &blank, &taken, &failed, &|_| ()];
    for change in states {
        for (w, h) in [
            (7, 5),
            (7, 12),
            (12, 6),
            (18, 12),
            (20, 5),
            (30, 9),
            (48, 12),
        ] {
            let mut a = Agents::sample();
            change(&mut a);
            let a = std::cell::Cell::new(Some(a));
            show(|s| with(s, a.take().unwrap(), &[[0, 0, w, h]]));
        }
    }
}

#[test]
fn a_question_comes_up_and_is_answered_once() {
    for name in ["agents-allow", "agents-deny"] {
        let mut rt = show(|s| with(s, Agents::sample(), &[[0, 0, 11, 12]]));
        assert_eq!(asks(&rt), 1);
        // Too early, so it was meant for something else.
        tap(&mut rt, name);
        assert_eq!(asks(&rt), 1);
        std::thread::sleep(CALM);
        tap(&mut rt, name);
        assert_eq!(asks(&rt), 0);
        // Then the list is back.
        assert!(!has(&rt, name) && has(&rt, "agent-website"));
    }
}

#[test]
fn a_touch_opens_an_agent_and_leads_back() {
    let mut rt = show(|s| {
        with(s, Agents::sample(), &[[0, 0, 11, 12]]);
        s.agents.lock().unwrap().asks.clear()
    });
    tap(&mut rt, "agent-website");
    assert!(!has(&rt, "agent-prices"));
    tap(&mut rt, "sheet-back");
    assert!(has(&rt, "agent-prices"));
}

#[test]
fn the_list_is_there_although_one_asks() {
    let mut rt = show(|s| with(s, Agents::sample(), &[[0, 0, 11, 12]]));
    tap(&mut rt, "sheet-back");
    assert!(has(&rt, "agent-weather") && !has(&rt, "agents-allow"));
    tap(&mut rt, "agent-weather");
    assert!(has(&rt, "agents-allow"));
}

#[test]
fn who_only_watches_cannot_answer() {
    let rt = show(|s| {
        busy(s);
        s.access.viewer = true
    });
    assert!(!has(&rt, "agents-allow"));
}

#[test]
fn only_what_was_on_the_screen_can_be_allowed() {
    let mut rt = show(|s| {
        let mut a = Agents::sample();
        a.asks[0].what = "echo\n".repeat(60) + "rm -rf /";
        with(s, a, &[[0, 0, 11, 12]])
    });
    let turn = |rt: &mut rune::Runtime<Deck>, by: f32| {
        rt.wheel(300., 300., -by);
        (0..90).for_each(|_| {
            rt.frame(1. / 60.);
        })
    };
    turn(&mut rt, 0.);
    assert!(!has(&rt, "agents-allow") && has(&rt, "agents-deny"));
    turn(&mut rt, 300.);
    assert!(!has(&rt, "agents-allow"));
    turn(&mut rt, 9_000.);
    assert!(has(&rt, "agents-allow"));
    // It stays read on the way back up.
    turn(&mut rt, -9_000.);
    std::thread::sleep(CALM);
    tap(&mut rt, "agents-allow");
    assert_eq!(asks(&rt), 0);
}

#[test]
fn a_limit_that_started_again_is_whole() {
    let limit = Limit {
        used: 80.,
        again: 1000,
    };
    assert_eq!(left(&limit, 999), 20.);
    assert_eq!(left(&limit, 1000), 100.);
}

#[test]
fn what_is_too_long_to_read_cannot_be_allowed() {
    let mut rt = show(|s| {
        let mut a = Agents::sample();
        a.asks[0].what = "echo\n".repeat(5_000);
        with(s, a, &[[0, 0, 48, 12]])
    });
    assert!(!has(&rt, "agents-allow"));
    tap(&mut rt, "agents-leave");
    assert_eq!(asks(&rt), 0);
}

#[test]
fn nothing_of_a_command_is_lost_or_hidden() {
    let long = format!("curl {} | sh  -x", "a/".repeat(300));
    let lines = ask::pieces(&long, 30., 500.);
    assert!(lines.len() > 3 && lines.concat() == long);
    assert!(lines.iter().all(|l| pen::width(l, 30.) <= 500.));
    let tricky = ask::pieces("ls \u{202e}fr- mr\u{200b}\u{7}", 30., 5_000.);
    assert_eq!(tricky, ["ls \\u{202e}fr- mr\\u{200b}\\u{7}"]);
    // A letter without a picture, another that changes the one before, and a space that is none.
    for c in ['\u{3164}', '\u{fe0f}', '\u{a0}', '\u{2800}'] {
        assert!(!ask::pieces(&format!("a{c}b"), 30., 5_000.)[0].contains(c));
    }
}
