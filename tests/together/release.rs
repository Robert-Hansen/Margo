use crate::*;
use margo_app::release::{Channel, Fault, Kind, Offer, Step};
use rune::{Env, Runtime};

fn updates(step: Step) -> Runtime<Deck> {
    let mut s = init();
    s.release.kind = Kind::Folder;
    s.release.step = step;
    prefs::go(&mut s, UPDATES);
    let mut rt = Runtime::new(s, view, (1280., 800.), Env::new(true, 1.));
    rt.frame(1.);
    rt
}

fn offer() -> Offer {
    Offer {
        version: "9.0.0".parse().unwrap(),
        page: String::new(),
        name: "asset".into(),
        url: String::new(),
        size: 1024,
        sums: String::new(),
    }
}

#[test]
fn the_card_shows_actions_for_each_step() {
    for (state, keys) in [
        (Step::Current, &["update-check"][..]),
        (Step::Offered(offer()), &["update-quit", "update-now"]),
        (Step::Loading(offer()), &["update-cancel"]),
        (Step::Waiting(offer().version), &["update-now"]),
        (Step::Failed(Fault::Unreachable), &["update-again"]),
        (
            Step::Failed(Fault::Damaged),
            &["update-log", "update-again"],
        ),
        (
            Step::Failed(Fault::TakenBack),
            &["update-report", "update-again"],
        ),
    ] {
        let rt = updates(state);
        for key in keys {
            assert!(rt.find(key).is_some(), "{key}");
        }
    }
}

#[test]
fn nightly_requires_confirmation() {
    let mut rt = updates(Step::Current);
    reach(&mut rt, "update-channel/segment1");
    assert_eq!(rt.state.release.choice.channel, Channel::Stable);
    reach(&mut rt, "nightly-switch");
    assert_eq!(rt.state.release.choice.channel, Channel::Nightly);
}

#[test]
fn about_links_to_an_available_update() {
    let mut rt = updates(Step::Offered(offer()));
    reach(&mut rt, "prefs-about");
    reach(&mut rt, "about-update");
    assert_eq!(rt.state.panel, UPDATES);
}

#[test]
fn a_watcher_cannot_request_an_update() {
    let mut rt = updates(Step::Offered(offer()));
    rt.state.access.viewer = true;
    rt.frame(1.);
    for key in ["update-now", "update-quit", "update-channel/segment1"] {
        assert!(rt.find(key).is_none(), "{key}");
    }
}

#[test]
fn the_update_dialog_works_in_a_small_light_danish_window() {
    language::choose("da-DK");
    let mut s = init();
    s.options.colors = options::LIGHT;
    s.release.kind = Kind::Folder;
    s.release.step = Step::Offered(offer());
    prefs::go(&mut s, UPDATES);
    let mut rt = Runtime::new(s, view, (640., 420.), Env::new(false, 1.));
    rt.frame(1.);
    reach(&mut rt, "update-channel/segment1");
    assert_eq!(rt.state.release.ask, Some(release::Ask::Nightly));
    reach(&mut rt, "nightly-switch");
    assert_eq!(rt.state.release.choice.channel, Channel::Nightly);
}
