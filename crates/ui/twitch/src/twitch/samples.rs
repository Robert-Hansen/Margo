//! Made-up moments, for pictures and tests.
use super::*;
use used::Service;

/// Somebody who is signed in, with these widgets.
fn with(s: &mut Deck, t: Twitch, widgets: &[(usize, [i32; 4])]) {
    let mut hub = links::Hub::default();
    hub.used.add(Service::Twitch);
    hub.loaded = true;
    hub.twitch = t;
    *s.links.lock().unwrap() = hub;
    let place = |(kind, [x, y, w, h]): &(usize, [i32; 4])| layout::placed(*kind, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0
}

/// Somebody who just signed in, before anything was read.
pub fn soon(s: &mut Deck) {
    let t = Twitch {
        state: "ready".into(),
        me: Twitch::sample().me,
        ..Default::default()
    };
    with(
        s,
        t,
        &[
            (kinds::TWITCH_LIVE, [0, 0, 12, 12]),
            (kinds::TWITCH_CHANNEL, [12, 0, 10, 6]),
            (kinds::TWITCH_ADS, [12, 6, 10, 6]),
            (kinds::TWITCH_STREAM, [22, 0, 13, 12]),
            (kinds::TWITCH_RAID, [35, 0, 13, 12]),
        ],
    );
    choose(s, 1, "bramble")
}

fn choose(s: &Deck, i: usize, login: &str) {
    s.work.set(s.layouts[0][i].id, login.into(), 0)
}

/// For watching others.
pub fn watching(s: &mut Deck) {
    let mut t = Twitch::sample();
    // One of them is not live.
    if let Some(c) = t.channels.iter_mut().find(|c| c.login == "nova") {
        c.since = None;
        c.next = Some(now() + 2 * 86_400)
    }
    with(
        s,
        t,
        &[
            (kinds::TWITCH_LIVE, [0, 0, 16, 12]),
            (kinds::TWITCH_CHAT, [16, 0, 19, 12]),
            (kinds::TWITCH_CHANNEL, [35, 0, 13, 6]),
            (kinds::TWITCH_CHANNEL, [35, 6, 13, 6]),
        ],
    );
    choose(s, 1, "bramble");
    choose(s, 2, "pixelfern");
    choose(s, 3, "nova")
}

/// For the own stream.
pub fn streaming(s: &mut Deck) {
    with(
        s,
        Twitch::sample(),
        &[
            (kinds::TWITCH_STREAM, [0, 0, 13, 12]),
            (kinds::TWITCH_CHAT, [13, 0, 14, 12]),
            (kinds::TWITCH_ASK, [27, 0, 11, 12]),
            (kinds::TWITCH_ADS, [38, 0, 10, 6]),
            (kinds::TWITCH_EVENTS, [38, 6, 10, 6]),
        ],
    )
}

/// What a finger opens: a message, a prediction, questions and a raid.
pub fn touched(s: &mut Deck) {
    let mut t = Twitch::sample_prediction();
    t.hold("", "4");
    t.target = Some("kofi_plays".into());
    with(
        s,
        t,
        &[
            (kinds::TWITCH_CHAT, [0, 0, 19, 12]),
            (kinds::TWITCH_ASK, [19, 0, 13, 12]),
            (kinds::TWITCH_RAID, [32, 0, 16, 12]),
        ],
    )
}

/// A chat with the messages to choose from, and a raid in small sizes.
pub fn picking(s: &mut Deck) {
    let mut t = Twitch::sample();
    t.target = Some("kofi_plays".into());
    with(
        s,
        t,
        &[
            (kinds::TWITCH_CHAT, [0, 0, 16, 12]),
            (kinds::TWITCH_CHAT, [16, 0, 9, 6]),
            (kinds::TWITCH_RAID, [16, 6, 9, 6]),
            (kinds::TWITCH_RAID, [25, 0, 6, 4]),
            (kinds::TWITCH_RAID, [25, 4, 23, 8]),
        ],
    );
    let id = s.layouts[0][0].id;
    s.links.lock().unwrap().twitch.picking = Some(id)
}

/// A chat that shows which others there are, and smaller ones.
pub fn choosing(s: &mut Deck) {
    with(
        s,
        Twitch::sample(),
        &[
            (kinds::TWITCH_CHAT, [0, 0, 19, 12]),
            (kinds::TWITCH_CHAT, [19, 0, 10, 12]),
            (kinds::TWITCH_CHAT, [29, 0, 19, 6]),
            (kinds::TWITCH_CHAT, [29, 6, 9, 6]),
        ],
    );
    for (i, login) in ["bramble", "kofi_plays", "", "nova"].iter().enumerate() {
        choose(s, i, login)
    }
    let id = s.layouts[0][0].id;
    s.links.lock().unwrap().twitch.choosing = Some(id)
}

/// Chats: a usual one, a timeout, a ban and somebody who was touched.
pub fn chats(s: &mut Deck) {
    let mut t = Twitch::sample();
    t.bars.insert("nova".into(), Bar::Timeout);
    t.bars.insert("pixelfern".into(), Bar::Banned);
    t.hold("bramble", "6");
    let place = |i: i32| (kinds::TWITCH_CHAT, [i * 12, 0, 12, 12]);
    with(s, t, &[0, 1, 2, 3].map(place));
    for (i, login) in ["otto", "nova", "pixelfern", "bramble"].iter().enumerate() {
        choose(s, i, login)
    }
}

/// The settings of a chat and of the questions, beside the display.
pub fn chat_settings(s: &mut Deck) {
    streaming(s);
    s.panel = 2;
    layout::select(s, 1)
}

pub fn question_settings(s: &mut Deck) {
    streaming(s);
    s.panel = 2;
    layout::select(s, 2)
}

/// Nothing runs, and the ads do.
pub fn waiting(s: &mut Deck) {
    let mut t = Twitch::sample();
    t.poll = None;
    t.ads = Some(Ads {
        until: Some(now() + 64),
        length: 180,
        ..Default::default()
    });
    with(
        s,
        t,
        &[
            (kinds::TWITCH_ASK, [0, 0, 13, 12]),
            (kinds::TWITCH_RAID, [13, 0, 16, 12]),
            (kinds::TWITCH_EVENTS, [29, 0, 11, 12]),
            (kinds::TWITCH_ADS, [40, 0, 8, 6]),
        ],
    )
}

/// The smaller sizes.
pub fn small(s: &mut Deck) {
    with(
        s,
        Twitch::sample(),
        &[
            (kinds::TWITCH_LIVE, [0, 0, 21, 6]),
            (kinds::TWITCH_LIVE, [21, 0, 8, 6]),
            (kinds::TWITCH_STREAM, [29, 0, 13, 6]),
            (kinds::TWITCH_CHANNEL, [42, 0, 6, 6]),
            (kinds::TWITCH_CHAT, [0, 6, 30, 3]),
            (kinds::TWITCH_ADS, [30, 6, 10, 6]),
        ],
    );
    choose(s, 3, "pixelfern");
    choose(s, 4, "bramble")
}

/// A message is being written.
pub fn writing(s: &mut Deck) {
    watching(s);
    let mut hub = s.links.lock().unwrap();
    hub.twitch.write("bramble", None);
    if let Some(m) = &mut hub.twitch.typing {
        m.text = "try the left door, there is a bench".into()
    }
}
