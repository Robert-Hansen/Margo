use crate::*;
use margo_app::voice::*;
use serde_json::json;

fn run(scene: fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn one(s: &mut Deck) {
    call_scene(s);
    s.layouts[0].truncate(1)
}

#[test]
fn mute_and_deafen_work_like_in_discord() {
    let mut rt = run(one);
    testing::tap(&mut rt, "voice-mute");
    assert!(rt.state.voice.mute && !rt.state.voice.deaf);
    testing::tap(&mut rt, "voice-deafen");
    assert!(rt.state.voice.mute && rt.state.voice.deaf);
    testing::tap(&mut rt, "voice-mute");
    assert!(!rt.state.voice.mute && !rt.state.voice.deaf);
}

#[test]
fn favorites_are_kept_and_joined() {
    let mut rt = run(screen_scene);
    testing::tap(&mut rt, "voice-heart-2");
    assert!(rt.state.voice.is_favorite("2"));
    testing::tap(&mut rt, "voice-heart-2");
    assert!(!rt.state.voice.is_favorite("2"));
    testing::tap(&mut rt, "voice-channel-1");
    assert!(!rt.state.voice.open && rt.state.voice.note.is_some());
    rt.state.layouts[0].truncate(1);
    rt.frame(0.016);
    assert!(rt.find("voice-join-0").is_some());
    testing::tap(&mut rt, "voice-channels");
    assert!(rt.state.voice.open && rt.state.voice.server.is_none());
}

#[test]
fn one_person_gets_their_own_volume() {
    use rune::TouchPhase::*;

    let mut rt = run(|s| {
        one(s);
        s.voice.me = Some("4".into())
    });
    // There is no volume for oneself.
    assert!(rt.find("voice-person-3").is_none());
    testing::tap(&mut rt, "voice-person-1");
    let ([x, y, w, h], _) = rt.presented("voice-volume").unwrap();
    assert!(h > 55.);
    rt.touch(1, Started, x + w * 0.5, y + h / 2., 0.);
    rt.touch(1, Moved, x + w * 0.3, y + h / 2., 0.1);
    rt.touch(1, Ended, x + w * 0.25, y + h / 2., 0.2);
    rt.frame(0.016);
    assert_eq!(rt.state.voice.chosen().unwrap().volume, 50.);
    testing::tap(&mut rt, "voice-person-mute");
    assert!(rt.state.voice.chosen().unwrap().quiet);
    // The page closes when the person leaves.
    let mut call = json!({"id":"1","name":"a","server":null,"people":[]});
    rt.state.voice.receive(&json!({"call":call.take()}));
    assert!(rt.state.voice.person.is_none());
}

#[test]
fn messages_show_only_when_wanted() {
    let mut m = State::sample();
    let one = json!({"message":{"title":"Al","body":"Hi","icon":null}});
    m.receive(&one);
    assert!(m.messages.is_empty());
    m.options.messages = true;
    for _ in 0..5 {
        m.receive(&one)
    }
    assert_eq!(m.messages.len(), MESSAGES);
    // Without the permission the switch goes back.
    m.receive(&json!({"state":"ready","messages":false}));
    assert!(!m.options.messages);
    let mut rt = run(person_scene);
    testing::tap(&mut rt, "voice-message-1");
    assert_eq!(rt.state.voice.messages.len(), 1);
    let mut rt = run(settings_scene);
    testing::tap(&mut rt, "voice-popups");
    assert!(rt.state.voice.options.messages);
    testing::tap(&mut rt, "voice-favorites");
    assert!(!rt.state.voice.setup);
}

#[test]
fn every_size_fits_a_big_call() {
    for w in 6..=24 {
        for h in 4..=8 {
            let mut s = init();
            call_scene(&mut s);
            s.layouts[0] = vec![layout::voice_sample(w, h)];
            let people = &mut s.voice.call.as_mut().unwrap().people;
            let first = people[0].clone();
            people.resize(25, first);
            let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
            rt.frame(0.);
            for key in ["voice-mute", "voice-deafen", "voice-leave"] {
                let ([_, _, bw, bh], _) = rt.presented(key).unwrap();
                assert!(bw >= 60. && bh >= 55., "{key} {bw}x{bh} at {w}x{h}");
            }
        }
    }
}
