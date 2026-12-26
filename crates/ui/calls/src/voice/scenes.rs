//! Scenes for pictures and tests.
use super::*;

pub fn call_scene(s: &mut Deck) {
    widget(s, 8, 4);
    s.voice = State::sample();
    for (n, w, h) in [(8, 6, 4), (14, 14, 8), (28, 16, 4)] {
        let mut more = layout::voice_sample(w, h);
        more.place(n, 0);
        s.layouts[0].push(more)
    }
}

pub fn person_scene(s: &mut Deck) {
    call_scene(s);
    s.voice.person = Some("2".into());
    s.voice.call.as_mut().unwrap().people[1].volume = 65.;
    message_scene(s)
}

pub fn message_scene(s: &mut Deck) {
    s.voice.options.messages = true;
    for (title, body) in [
        ("Alex (#general)", "Are you joining tonight?"),
        (
            "Sam",
            "I found the map we talked about last week, it is much bigger than I remembered it to be.",
        ),
    ] {
        s.voice
            .receive(&json!({"message":{"title":title,"body":body,"icon":null}}))
    }
}

pub fn settings_scene(s: &mut Deck) {
    screen_scene(s);
    s.voice.setup = true;
    s.voice.options.hush = true
}

pub fn idle_scene(s: &mut Deck) {
    call_scene(s);
    s.voice.call = None;
    s.voice.favorites = ["Gaming", "Lounge", "Music room", "Late night talks"]
        .iter()
        .enumerate()
        .map(|(i, name)| Channel {
            id: i.to_string(),
            name: name.to_string(),
            server: "My server".into(),
        })
        .collect();
}

pub fn connect_scene(s: &mut Deck) {
    call_scene(s);
    s.voice = State {
        status: Status::Connect,
        ..Default::default()
    }
}

pub fn screen_scene(s: &mut Deck) {
    idle_scene(s);
    let m = &mut s.voice;
    m.open = true;
    m.servers = ["My server", "Friends", "Rust developers"]
        .iter()
        .enumerate()
        .map(|(i, name)| Server {
            id: i.to_string(),
            name: name.to_string(),
        })
        .collect();
    m.server = Some("0".into());
    m.channels = Some(m.favorites.clone());
    m.favorites.truncate(2);
}
