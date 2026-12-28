//! What Margo knows about Twitch. The helper program talks to it and sends the parts that
//! changed. The state here is shared by the settings window and the touch display.
mod ask;
mod chat;
mod sample;

pub use ask::*;
pub use chat::*;

use margo_services_player::{language, t, ytm::decode_art};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// The client id of Margo on Twitch. Public, not a secret. It comes from
/// <https://dev.twitch.tv/console/apps>, where Margo has to be a public client. Without one
/// nobody can sign in.
const APP: &str = "jgnriaifdkgpb9q3rf5bvycwamrtn5";

/// Pixels along one side of the picture of a channel.
pub const FACE: u32 = 96;
/// How long a second tap counts as a yes.
const SURE: Duration = Duration::from_secs(4);
/// How long a touched message keeps the chat still.
const HELD: Duration = Duration::from_secs(20);

pub fn app() -> Option<&'static str> {
    if cfg!(any(test, feature = "testing")) {
        return Some("test");
    }
    Some(APP).filter(|a| !a.is_empty())
}

/// Seconds since 1970, as all times here are.
pub fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs() as i64
}

/// What the widgets on the screens need. The helper program reads nothing else.
#[derive(Clone, Default, PartialEq, Debug, Serialize)]
pub struct Wants {
    /// The followed channels that are live.
    pub live: bool,
    pub mine: bool,
    pub events: bool,
    pub ask: bool,
    pub ads: bool,
    /// The names of channels whose chat is shown. An empty one is the person's own.
    pub chats: Vec<String>,
    /// The names of channels that are shown by themselves.
    pub ones: Vec<String>,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Me {
    pub id: String,
    pub login: String,
    pub name: String,
    /// Only partners and affiliates have polls, predictions and ads.
    pub partner: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Channel {
    pub id: String,
    pub login: String,
    pub name: String,
    pub game: String,
    pub viewers: u64,
    /// When the stream began, while it is live.
    pub since: Option<i64>,
    /// When the next planned stream begins.
    pub next: Option<i64>,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Live {
    pub all: Vec<Channel>,
    /// How many channels the person follows.
    pub follows: u64,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Mine {
    pub since: Option<i64>,
    pub viewers: u64,
    /// The viewers of the last hour, oldest first.
    pub trail: Vec<u64>,
    pub followers: u64,
    pub subs: u64,
    pub peak: u64,
}

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Raid,
    Sub,
    /// Somebody gave subscriptions to others.
    Gift,
    Follow,
    Bits,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Event {
    pub what: What,
    pub name: String,
    /// Viewers of a raid, months of a subscription, gifts or bits.
    pub number: u64,
    pub at: i64,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Ads {
    /// When the next ad begins, if one is planned.
    pub next: Option<i64>,
    /// How often the next one can still be put off.
    pub snoozes: u64,
    /// When the ads that run now end, and how many seconds they last.
    pub until: Option<i64>,
    pub length: i64,
    /// Twitch does not say when ads are planned.
    pub unknown: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Raid {
    pub name: String,
    /// When Twitch sends the viewers on.
    pub at: i64,
}

#[derive(Clone, Default)]
pub struct Twitch {
    /// code, ready, expired, denied, late, lost, stopped or locked. Empty while connecting.
    pub state: String,
    /// What the person enters on the page of Twitch, and where that page is.
    pub code: String,
    pub link: String,
    pub me: Me,
    /// None until it was read.
    pub live: Option<Live>,
    pub channels: Vec<Channel>,
    /// Whether the channels were read.
    pub named: bool,
    pub chats: HashMap<String, Vec<Line>>,
    pub mine: Option<Mine>,
    /// None until the followers were read.
    pub events: Option<Vec<Event>>,
    pub poll: Option<Poll>,
    pub prediction: Option<Prediction>,
    pub ads: Option<Ads>,
    pub raid: Option<Raid>,
    pub faces: HashMap<String, rune::Pixels>,
    /// What the helper program was told last. None while it should not connect.
    pub wants: Option<Wants>,
    pub note: Option<(Instant, String)>,
    /// The button that asks for a second tap.
    pub sure: Option<(String, Instant)>,
    pub held: Option<Held>,
    pub typing: Option<Typing>,
    /// The widget that shows the messages to choose from.
    pub picking: Option<u64>,
    /// The chat widget that shows whose chat it can be.
    pub choosing: Option<u64>,
    pub back: Option<Back>,
    /// Counts how often a button took a chat back to its newest message.
    pub turn: u64,
    /// The chats that the person cannot take part in.
    pub bars: HashMap<String, Bar>,
    /// The channel that the raid page shows.
    pub target: Option<String>,
}

fn read<T: DeserializeOwned>(v: &Value, to: &mut T) {
    // Something unexpected in one message keeps what was known.
    if let Ok(new) = serde_json::from_value(v.clone()) {
        *to = new
    }
}

impl Twitch {
    pub fn ready(&self) -> bool {
        self.state == "ready"
    }

    /// Whether a widget has something to show. It stays while the connection is lost for a
    /// moment.
    pub fn shows(&self) -> bool {
        self.ready() || self.state == "lost" && !self.me.id.is_empty()
    }

    /// Nothing is connected now. The pictures stay.
    pub fn rest(&mut self) {
        *self = Self {
            faces: std::mem::take(&mut self.faces),
            ..Default::default()
        }
    }

    /// The parts that changed, from the helper program.
    pub fn receive(&mut self, v: &Value) {
        let Some(parts) = v.as_object() else { return };
        for (part, v) in parts {
            match part.as_str() {
                "state" => read(v, &mut self.state),
                "code" => read(v, &mut self.code),
                "link" => read(v, &mut self.link),
                "me" => read(v, &mut self.me),
                "live" => read(v, &mut self.live),
                "channels" => {
                    read(v, &mut self.channels);
                    self.named = true
                }
                "mine" => read(v, &mut self.mine),
                "events" => read(v, &mut self.events),
                "poll" => read(v, &mut self.poll),
                "prediction" => read(v, &mut self.prediction),
                "ads" => read(v, &mut self.ads),
                "raid" => read(v, &mut self.raid),
                "chat" => self.hear(v),
                "barred" => self.bar(v),
                "note" => self.say(v.as_str().unwrap_or_default()),
                "face" => {
                    if let (Some(id), Some(art)) = (v["id"].as_str(), decode_art(v, FACE)) {
                        self.faces.insert(id.into(), art);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn say(&mut self, note: &str) {
        self.note = Some((Instant::now(), note.into()))
    }

    /// Lets go of what only counts for a moment. Says whether something changed.
    pub fn tick(&mut self) -> bool {
        let mut news = false;
        let old = |at: Option<Instant>, most| at.is_some_and(|at| at.elapsed() > most);
        if old(self.note.as_ref().map(|n| n.0), Duration::from_secs(5)) {
            self.note = None;
            news = true
        }
        if old(self.sure.as_ref().map(|s| s.1), SURE) {
            self.sure = None;
            news = true
        }
        if old(self.held.as_ref().map(|h| h.at), HELD) {
            self.held = None;
            news = true
        }
        if self.raid.as_ref().is_some_and(|r| r.at <= now()) {
            self.raid = None;
            news = true
        }
        news
    }

    /// Whether this is the second tap. The first one asks for it.
    pub fn sure(&mut self, button: &str) -> bool {
        let second = self.sure.take().is_some_and(|s| s.0 == button);
        if !second {
            self.sure = Some((button.into(), Instant::now()))
        }
        second
    }

    pub fn asks(&self, button: &str) -> bool {
        self.sure.as_ref().is_some_and(|s| s.0 == button)
    }

    /// The channel of a name. An empty one is the person's own.
    pub fn channel(&self, login: &str) -> Option<&Channel> {
        let login = self.login(login);
        self.channels.iter().find(|c| c.login == login)
    }

    /// The name in addresses, with that of the person for an empty one.
    pub fn login<'a>(&'a self, login: &'a str) -> &'a str {
        if login.is_empty() {
            &self.me.login
        } else {
            login
        }
    }

    pub fn is_mine(&self, login: &str) -> bool {
        self.login(login) == self.me.login
    }

    /// Whether a chat goes on while nobody sees it. The person's own does, until they choose:
    /// whoever streams should miss nothing.
    pub fn goes_on(&self, chat: &Kept) -> bool {
        chat.goes_on.unwrap_or_else(|| self.is_mine(&chat.channel))
    }

    /// The live channels that viewers can be sent to.
    pub fn others(&self) -> Vec<&Channel> {
        let all = self.live.iter().flat_map(|l| &l.all);
        all.filter(|c| c.id != self.me.id).collect()
    }
}

/// The name of a channel as Twitch has it in addresses, from what somebody typed or pasted.
pub fn login(text: &str) -> Option<String> {
    let text = text.trim().trim_end_matches('/');
    let name = text.rsplit(['/', '@']).next()?.to_lowercase();
    let fine = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    ((2..=25).contains(&name.len()) && name.bytes().all(fine)).then_some(name)
}

/// Viewers and points in few characters.
pub fn short(n: u64) -> String {
    let tenth = |n: u64, unit: u64| {
        // Never rounded up, or 999,999 would be a thousand thousands.
        if n >= unit * 100 {
            return (n / unit).to_string();
        }
        let v = (n * 10 / unit) as f64 / 10.;
        language::decimal(v, usize::from(v.fract() > 0.))
    };
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => t!("twitch-thousands", count = tenth(n, 1_000)),
        _ => t!("twitch-millions", count = tenth(n, 1_000_000)),
    }
}

/// Minutes and seconds up to a moment.
pub fn left(until: i64) -> String {
    let s = (until - now()).max(0);
    if s >= 3600 {
        clock(s)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// How long something goes on already.
pub fn clock(s: i64) -> String {
    let s = s.max(0);
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_what_was_sent_changes() {
        let mut t = Twitch::default();
        t.receive(&json!({"state":"ready","me":{"id":"1","login":"kim","name":"Kim"}}));
        t.receive(&json!({"live":{"all":[{"id":"2","login":"nova","viewers":5}],"follows":3}}));
        t.receive(&json!({"poll":{"id":"p","title":"A?","choices":[],"until":9}}));
        assert!(t.ready() && t.me.name == "Kim" && t.live.as_ref().unwrap().follows == 3);
        // Something unexpected keeps what was known, and nothing means it is over.
        t.receive(&json!({"live":{"all":7},"poll":null}));
        assert!(t.live.is_some() && t.poll.is_none());
    }

    #[test]
    fn an_empty_name_is_your_own() {
        let t = Twitch::sample();
        assert_eq!(t.channel("").unwrap().id, t.me.id);
        assert!(t.is_mine("") && !t.is_mine("pixelfern"));
        assert!(t.others().iter().all(|c| c.id != t.me.id));
    }

    #[test]
    fn names_of_channels() {
        for (typed, name) in [
            (" Pixelfern ", Some("pixelfern")),
            ("https://www.twitch.tv/kofi_plays/", Some("kofi_plays")),
            ("@nova", Some("nova")),
            ("two words", None),
            ("", None),
        ] {
            assert_eq!(login(typed).as_deref(), name, "{typed}");
        }
    }

    #[test]
    fn numbers_stay_short() {
        for (n, text) in [
            (0, "0"),
            (999, "999"),
            (2_149, "2.1K"),
            (12_000, "12K"),
            (999_999, "999K"),
            (1_250_000, "1.2M"),
        ] {
            assert_eq!(short(n), text);
        }
        assert_eq!(clock(6_130), "1:42:10");
    }

    #[test]
    fn a_second_tap_means_yes() {
        let mut t = Twitch::default();
        assert!(!t.sure("ad") && t.asks("ad"));
        // Another button starts anew.
        assert!(!t.sure("end") && !t.asks("ad"));
        assert!(t.sure("end") && t.sure.is_none());
    }
}
