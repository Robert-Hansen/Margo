//! Made-up channels, for previews, pictures and tests.
use super::*;

const CHANNELS: [(&str, &str, &str, u64, i64); 5] = [
    ("pixelfern", "Pixelfern", "Stardew Valley", 2_140, 8_040),
    ("kofi_plays", "Kofi Plays", "Rocket League", 860, 3_100),
    ("nova", "Nova", "Just Chatting", 412, 12_300),
    ("bramble", "Bramble", "Hollow Knight", 96, 5_400),
    ("otto", "Otto", "Chess", 58, 900),
];

const CHAT: [(&str, &str, &str); 8] = [
    ("pip", "#4D6B1A", "finally caught a stream!"),
    ("fen_", "#96307A", "hi everyone"),
    ("mossy_cat", "#0F766E", "that jump was so clean"),
    ("Tobi", "#A8480B", "how long have you been stuck here?"),
    (
        "lunaria",
        "#1D5FA8",
        "try the left door, there is a bench behind it",
    ),
    ("Tobi", "#A8480B", "oh nice"),
    ("Kofi Plays", "", "hello from the raid!"),
    ("fen_", "#96307A", "one more run!"),
];

fn choices(all: &[(&str, u64)]) -> Vec<Choice> {
    let choice = |(title, count): &(&str, u64)| Choice {
        id: title.to_lowercase(),
        title: (*title).into(),
        count: *count,
    };
    all.iter().map(choice).collect()
}

fn channel(login: &str, name: &str, game: &str, viewers: u64, age: i64) -> Channel {
    Channel {
        id: login.into(),
        login: login.into(),
        name: name.into(),
        game: game.into(),
        viewers,
        since: Some(now() - age),
        next: None,
    }
}

impl Twitch {
    pub fn sample() -> Self {
        let now = now();
        let mut all: Vec<_> = CHANNELS
            .iter()
            .map(|(login, name, game, viewers, age)| channel(login, name, game, *viewers, *age))
            .collect();
        let live = Live {
            all: all.clone(),
            follows: 23,
        };
        all.push(channel("margo", "Margo", "Hollow Knight", 128, 6_130));
        let lines: Vec<_> = CHAT
            .iter()
            .enumerate()
            .map(|(i, (name, color, text))| Line {
                id: i.to_string(),
                user: (*name).into(),
                name: (*name).into(),
                login: name.to_lowercase(),
                color: (*color).into(),
                text: (*text).into(),
            })
            .collect();
        let chats = all.iter().map(|c| (c.login.clone(), lines.clone()));
        let event = |what, name: &str, number, minutes: i64| Event {
            what,
            name: name.into(),
            number,
            at: now - minutes * 60,
        };
        Self {
            state: "ready".into(),
            me: Me {
                id: "margo".into(),
                login: "margo".into(),
                name: "Margo".into(),
                partner: true,
            },
            live: Some(live),
            chats: chats.collect(),
            channels: all,
            mine: Some(Mine {
                since: Some(now - 6_130),
                viewers: 128,
                trail: vec![52, 44, 58, 71, 66, 84, 80, 97, 92, 110, 104, 118, 128],
                followers: 14,
                subs: 3,
                peak: 151,
            }),
            events: Some(vec![
                event(What::Raid, "Kofi Plays", 42, 0),
                event(What::Sub, "lunaria", 6, 4),
                event(What::Follow, "fen_", 0, 9),
                event(What::Bits, "Tobi", 200, 21),
                event(What::Follow, "mossy_cat", 0, 34),
                event(What::Gift, "pip", 5, 48),
            ]),
            poll: Some(Poll {
                id: "poll".into(),
                title: "Which boss next?".into(),
                choices: choices(&[("Mantis", 24), ("Moth", 14), ("Knight", 8)]),
                until: now + 72,
                done: false,
            }),
            ads: Some(Ads {
                next: Some(now + 500),
                snoozes: 2,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    /// The same, with a prediction in place of the poll.
    pub fn sample_prediction() -> Self {
        Self {
            poll: None,
            prediction: Some(Prediction {
                id: "prediction".into(),
                title: "Beat it in under ten tries?".into(),
                choices: choices(&[("Yes", 12_400), ("No", 7_000)]),
                until: now() - 1,
                locked: true,
                right: None,
            }),
            ..Self::sample()
        }
    }
}
