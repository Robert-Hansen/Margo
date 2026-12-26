//! What Twitch tells by itself: which topics the widgets need, and the messages about them.
use super::*;
use reqwest::Method;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How many messages are remembered, as Twitch may send one twice.
const SEEN: usize = 50;

const CHAT: [&str; 4] = [
    "channel.chat.message",
    "channel.chat.message_delete",
    "channel.chat.clear_user_messages",
    "channel.chat.clear",
];
/// The topic that shows whether the person may read a chat.
const MESSAGES: &str = CHAT[0];
const EVENTS: [&str; 5] = [
    "channel.subscribe",
    "channel.subscription.message",
    "channel.subscription.gift",
    "channel.cheer",
    "channel.raid",
];
const ASK: [&str; 7] = [
    "channel.poll.begin",
    "channel.poll.progress",
    "channel.poll.end",
    "channel.prediction.begin",
    "channel.prediction.progress",
    "channel.prediction.lock",
    "channel.prediction.end",
];

/// Something that Twitch tells about a channel.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Topic {
    kind: &'static str,
    channel: String,
}

impl Topic {
    fn version(&self) -> &'static str {
        if self.kind == "channel.follow" {
            "2"
        } else {
            "1"
        }
    }

    fn condition(&self, me: &str) -> Value {
        let channel = self.channel.as_str();
        match self.kind {
            "channel.raid" => json!({"to_broadcaster_user_id":channel}),
            "channel.follow" => json!({"broadcaster_user_id":channel,"moderator_user_id":me}),
            kind if CHAT.contains(&kind) => json!({"broadcaster_user_id":channel,"user_id":me}),
            _ => json!({"broadcaster_user_id":channel}),
        }
    }
}

/// The connection that the messages come on.
#[derive(Default)]
pub struct Line {
    socket: Option<socket::Socket>,
    /// The one that takes its place, when Twitch asks to move.
    next: Option<socket::Socket>,
    session: Option<String>,
    /// What was asked for, with the ids to end it.
    made: BTreeMap<Topic, String>,
    /// Asking again would not help.
    refused: BTreeSet<Topic>,
    seen: VecDeque<String>,
}

impl Worker {
    fn topics(&self, me: &Me) -> BTreeSet<Topic> {
        let mut all = BTreeSet::new();
        let mut add = |kinds: &[&'static str], channel: &str| {
            all.extend(kinds.iter().map(|kind| Topic {
                kind,
                channel: channel.into(),
            }))
        };
        for login in &self.wants.chats {
            let login = if login.is_empty() { &me.login } else { login };
            if let Some(id) = self.known.get(login).and_then(|u| u["id"].as_str()) {
                add(&CHAT, id)
            }
        }
        if self.wants.events || self.wants.mine {
            add(&["channel.follow"], &me.id);
            add(&EVENTS, &me.id)
        }
        if self.wants.mine {
            add(&["stream.online", "stream.offline"], &me.id)
        }
        if self.wants.ask && me.partner {
            add(&ASK, &me.id)
        }
        if self.wants.ads && me.partner {
            add(&["channel.ad_break.begin"], &me.id)
        }
        all
    }

    /// Asks for the topics that are needed now, and ends the others.
    pub(crate) fn follow(&mut self) -> Result<(), Why> {
        let (Some(me), Some(api)) = (self.me.clone(), &self.api) else {
            return Ok(());
        };
        let wanted = self.topics(&me);
        if wanted.is_empty() {
            self.line = Line::default();
            self.tries.reset();
            return Ok(());
        }
        if self.line.socket.is_none() {
            let url = api.socket();
            return self.open(&url, false);
        }
        let Some(session) = self.line.session.clone() else {
            return Ok(());
        };
        let api = self.api.as_mut().ok_or(Why::Expired)?;
        let over: Vec<_> = self
            .line
            .made
            .keys()
            .filter(|t| !wanted.contains(t))
            .cloned()
            .collect();
        for topic in over {
            if let Some(id) = self.line.made.remove(&topic) {
                let query = [("id", id.as_str())];
                match api.call(&Method::DELETE, "eventsub/subscriptions", &query, None) {
                    Err(Why::Refused(..)) | Ok(_) => {}
                    Err(why) => return Err(why),
                }
            }
        }
        let mut bars = Vec::new();
        for topic in wanted {
            if self.line.made.contains_key(&topic) || self.line.refused.contains(&topic) {
                continue;
            }
            let body = json!({
                "type":topic.kind, "version":topic.version(), "condition":topic.condition(&me.id),
                "transport":{"method":"websocket","session_id":session},
            });
            match api.call(&Method::POST, "eventsub/subscriptions", &[], Some(&body)) {
                Ok(v) => {
                    let id = v["data"][0]["id"].as_str().unwrap_or_default();
                    if topic.kind == MESSAGES {
                        bars.push((topic.channel.clone(), "open"))
                    }
                    self.line.made.insert(topic, id.into());
                }
                Err(Why::Refused(status, _)) => {
                    if topic.kind == MESSAGES && status == 403 {
                        bars.push((topic.channel.clone(), "closed"))
                    }
                    self.line.refused.insert(topic);
                }
                Err(why) => return Err(why),
            }
        }
        for (channel, how) in bars {
            self.bar_id(&channel, how)
        }
        Ok(())
    }

    /// Tells the app whether the person may take part in a chat.
    pub(crate) fn bar(&self, login: &str, how: &str) {
        self.say("barred", json!({"channel":login,"how":how}))
    }

    fn bar_id(&self, id: &str, how: &str) {
        if let Some((login, _)) = self.known.iter().find(|(_, u)| u["id"] == id) {
            self.bar(login, how)
        }
    }

    /// Twitch ended a topic. After a ban, asking again would not help.
    fn revoked(&mut self, v: &Value) {
        let id = v["id"].as_str().unwrap_or_default();
        let over: Vec<_> = self
            .line
            .made
            .extract_if(.., |_, made| made == id)
            .collect();
        if v["status"] != "chat_user_banned" {
            return;
        }
        for (topic, _) in over {
            if topic.kind == MESSAGES {
                self.bar_id(&topic.channel, "banned")
            }
            self.line.refused.insert(topic);
        }
    }

    fn open(&mut self, url: &str, moves: bool) -> Result<(), Why> {
        self.opened += 1;
        let socket = socket::open(url, self.opened, self.news.clone());
        let socket = socket.ok_or(Why::Offline)?;
        if moves {
            self.line.next = Some(socket)
        } else {
            self.line.socket = Some(socket)
        }
        Ok(())
    }

    pub(crate) fn hear(&mut self, number: u64, heard: Heard) {
        let is = |s: &Option<socket::Socket>| s.as_ref().is_some_and(|s| s.number == number);
        let (current, next) = (is(&self.line.socket), is(&self.line.next));
        if !current && !next {
            return;
        }
        let m = match heard {
            Heard::Message(m) => m,
            // The old line goes on until Twitch ends it.
            Heard::Lost if next => {
                self.line.next = None;
                return;
            }
            Heard::Lost => {
                self.failed(Why::Offline);
                return;
            }
        };
        let session = &m["payload"]["session"];
        match m["metadata"]["message_type"].as_str() {
            Some("session_welcome") => {
                self.line.session = session["id"].as_str().map(str::to_owned);
                if next {
                    // Everything that was asked for moves along.
                    self.line.socket = self.line.next.take()
                }
                self.tries.reset();
                if let Err(why) = self.follow() {
                    self.failed(why)
                }
            }
            Some("session_reconnect") => {
                let url = session["reconnect_url"].as_str().unwrap_or_default();
                let ours = self.api.as_ref().is_some_and(|a| a.is_socket(url));
                if ours {
                    let _ = self.open(url, true);
                }
            }
            Some("notification") => self.notice(&m),
            Some("revocation") => self.revoked(&m["payload"]["subscription"]),
            _ => {}
        }
    }

    fn notice(&mut self, m: &Value) {
        let id = m["metadata"]["message_id"].as_str().unwrap_or_default();
        if self.line.seen.iter().any(|s| s == id) {
            return;
        }
        self.line.seen.push_back(id.into());
        if self.line.seen.len() > SEEN {
            self.line.seen.pop_front();
        }
        let kind = m["metadata"]["subscription_type"]
            .as_str()
            .unwrap_or_default();
        let event = &m["payload"]["event"];
        // Twitch says the same for a timeout and a ban. After a ban it also ends the topics.
        let mine = |me: &Me| event["target_user_id"] == me.id.as_str();
        if kind == "channel.chat.clear_user_messages" && self.me.as_ref().is_some_and(mine) {
            let login = event["broadcaster_user_login"].as_str();
            self.bar(login.unwrap_or_default(), "timeout")
        }
        if let Some(chat) = feed::chat(kind, event) {
            self.say("chat", chat)
        } else if self.feed.receive(kind, event) {
            self.share()
        } else if kind.starts_with("stream.") {
            self.soon("mine");
            self.soon("channels")
        }
    }

    /// The app gets what changed about the person's channel.
    pub(crate) fn share(&mut self) {
        self.show("events", self.feed.events());
        self.show("mine", self.feed.mine());
        self.show("poll", self.feed.poll.clone());
        self.show("prediction", self.feed.prediction.clone());
        self.show("ads", self.feed.ads.clone());
        self.soon("tidy")
    }
}
