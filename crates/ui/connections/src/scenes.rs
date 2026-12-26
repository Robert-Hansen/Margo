//! Made-up moments of the page, for pictures and tests.
use super::*;
use Service::{Calendar, Discord, Home, Hue, Music, Obs, Twitch};
use attempt::Fields;

fn using(s: &mut Deck, services: &[Service]) {
    let mut hub = links::Hub {
        loaded: true,
        ..Default::default()
    };
    for service in services {
        hub.used.add(*service);
    }
    *s.links.lock().unwrap() = hub;
    show(s)
}

pub fn list(s: &mut Deck) {
    using(s, &[Discord, Obs, Hue, Calendar, Music]);
    s.active = true;
    let mut hub = s.links.lock().unwrap();
    hub.discord = "ready";
    hub.studio.state = "password".into();
    hub.lamps.state = "ready".into();
    hub.used.switch(Calendar, false);
    hub.music = Some(false)
}

pub fn empty(s: &mut Deck) {
    using(s, &[])
}

pub fn add(s: &mut Deck) {
    using(s, &[Obs, Hue]);
    pick(s, "")
}

pub fn nothing(s: &mut Deck) {
    using(s, &[Obs]);
    pick(s, "fridge")
}

/// OBS, after a password that was wrong.
pub fn refused(s: &mut Deck) {
    using(s, &[]);
    set_up(s, Obs);
    s.link_form.secret = rune::TextEdit::new("wrong");
    let mut hub = s.links.lock().unwrap();
    // It cannot start anything in a picture, and does not need to.
    let _ = hub.attempt(Obs, Fields::default());
    drop(hub);
    s.link_form.fault = Some(Fault::Password)
}

/// Twitch, while it waits for the person.
pub fn code(s: &mut Deck) {
    using(s, &[]);
    set_up(s, Twitch);
    let mut hub = s.links.lock().unwrap();
    let _ = hub.attempt(Twitch, Fields::default());
    if let Some(attempt) = &mut hub.attempt {
        attempt.step = attempt::Step::Authorize
    }
    hub.twitch.code = "MKQZPTWH".into();
    hub.twitch.link = format!("{}activate", setup::TWITCH)
}

/// Home Assistant while Hue is used.
pub fn instead(s: &mut Deck) {
    using(s, &[Hue]);
    set_up(s, Home)
}

pub fn overlay_off(s: &mut Deck) {
    using(s, &[Discord]);
    s.active = false;
    set_up(s, Discord)
}

pub fn removing(s: &mut Deck) {
    using(s, &[Obs]);
    s.layouts[0] = vec![layout::placed(links::OBS, 0, 0, 10, 6)];
    set_up(s, Obs);
    s.link_form.removing = true
}
