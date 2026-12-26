//! The messages of a chat, the one that was touched, and the one that is being written.
use super::*;

/// How many messages of a chat are kept.
const LINES: usize = 80;
/// While one is touched, the ones after it wait. Not without end, though.
const WAITING: usize = 400;
/// The longest message that Twitch takes.
pub const LETTERS: usize = 500;

#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Line {
    pub id: String,
    /// The id of who wrote it.
    pub user: String,
    pub name: String,
    /// The colour of the name, such as `#1D5FA8`. Many people have none.
    pub color: String,
    pub text: String,
}

/// A message that was touched. The chat stands still so that it does not move away.
#[derive(Clone)]
pub struct Held {
    pub channel: String,
    pub id: String,
    pub at: Instant,
}

/// A message that is being written on the display.
#[derive(Clone, Default)]
pub struct Typing {
    /// The channel of the widget, empty for the person's own.
    pub channel: String,
    pub text: String,
    /// The message that it answers, and who wrote that.
    pub reply: Option<(String, String)>,
    /// Whether the keys show digits and signs.
    pub digits: bool,
}

/// How many messages of the person a chat widget keeps, and how long one may be.
pub const KEPT: usize = 30;
pub const KEPT_LETTERS: usize = 200;

/// The messages of a new widget.
fn first_messages() -> Vec<String> {
    let all = [
        t!("twitch-say-gg"),
        t!("twitch-say-hello"),
        t!("twitch-say-haha"),
        t!("twitch-say-nice"),
        t!("twitch-say-luck"),
        t!("twitch-say-thanks"),
        t!("twitch-say-later"),
    ];
    all.map(Into::into).into()
}

/// What a chat widget keeps: its channel in the first line, then a message in each line.
#[derive(Clone, PartialEq, Debug)]
pub struct Kept {
    pub channel: String,
    pub messages: Vec<String>,
}

impl Kept {
    pub fn read(source: &str) -> Self {
        let (channel, messages) = match source.split_once('\n') {
            Some((channel, rest)) => {
                let lines = rest.lines().filter(|l| !l.is_empty());
                (channel, lines.map(Into::into).collect())
            }
            None => (source, first_messages()),
        };
        Self {
            channel: channel.into(),
            messages,
        }
    }

    pub fn saved(&self) -> String {
        // Without messages the line ends all the same, so that the first ones do not return.
        format!("{}\n{}", self.channel, self.messages.join("\n"))
    }

    /// Adds a message. Says whether there was something to add.
    pub fn add(&mut self, text: &str) -> bool {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let good = (1..=KEPT_LETTERS).contains(&text.chars().count())
            && self.messages.len() < KEPT
            && !self.messages.contains(&text);
        if good {
            self.messages.push(text)
        }
        good
    }
}

impl Twitch {
    pub(crate) fn hear(&mut self, v: &Value) {
        let Some(channel) = v["channel"].as_str() else {
            return;
        };
        let lines = self.chats.entry(channel.into()).or_default();
        if v["line"].is_object()
            && let Ok(line) = serde_json::from_value::<Line>(v["line"].clone())
            && !lines.iter().any(|l| l.id == line.id)
        {
            lines.push(line)
        }
        if let Some(id) = v["gone"].as_str() {
            lines.retain(|l| l.id != id)
        }
        if let Some(user) = v["silenced"].as_str() {
            lines.retain(|l| l.user != user)
        }
        if v["cleared"] == true {
            lines.clear()
        }
        let held = self.held.as_ref().filter(|h| h.channel == channel);
        let most = if held.is_some() { WAITING } else { LINES };
        lines.drain(..lines.len().saturating_sub(most));
        if held.is_some_and(|h| !lines.iter().any(|l| l.id == h.id)) {
            self.held = None
        }
    }

    pub fn lines(&self, login: &str) -> &[Line] {
        self.chats.get(self.login(login)).map_or(&[], Vec::as_slice)
    }

    /// Touches a message, or lets go of it.
    pub fn hold(&mut self, login: &str, id: &str) {
        let same = self.held.take().is_some_and(|h| h.id == id);
        if !same {
            self.held = Some(Held {
                channel: self.login(login).into(),
                id: id.into(),
                at: Instant::now(),
            })
        }
    }

    /// The touched message of a chat, and how many came after it.
    pub fn held(&self, login: &str) -> Option<(&Line, usize)> {
        let held = self.held.as_ref()?;
        if held.channel != self.login(login) {
            return None;
        }
        let lines = self.lines(login);
        let at = lines.iter().position(|l| l.id == held.id)?;
        Some((&lines[at], lines.len() - at - 1))
    }

    pub fn write(&mut self, channel: &str, reply: Option<(String, String)>) {
        self.held = None;
        self.picking = None;
        self.typing = Some(Typing {
            channel: channel.into(),
            reply,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_keeps_its_channel_and_messages() {
        // Widgets from before had a channel alone.
        let mut kept = Kept::read("nova");
        assert_eq!(kept.channel, "nova");
        assert_eq!(kept.messages, first_messages());
        assert!(kept.add("  Drink\nsome water! "));
        assert_eq!(kept.messages.last().unwrap(), "Drink some water!");
        let long = "x".repeat(KEPT_LETTERS + 1);
        for bad in ["Drink some water!", " ", &long] {
            assert!(!kept.add(bad), "{bad}");
        }
        assert_eq!(Kept::read(&kept.saved()), kept);
        kept.messages.clear();
        assert!(Kept::read(&kept.saved()).messages.is_empty());
    }
    use serde_json::json;

    fn say(t: &mut Twitch, id: usize) {
        let line = json!({"id":id.to_string(),"user":(id % 2).to_string(),"name":"a","text":"b"});
        t.hear(&json!({"channel":"kim","line":line}))
    }

    #[test]
    fn old_messages_go() {
        let mut t = Twitch::default();
        for id in 0..100 {
            say(&mut t, id);
            say(&mut t, id);
        }
        assert_eq!(t.lines("kim").len(), LINES);
        t.hear(&json!({"channel":"kim","gone":"99"}));
        t.hear(&json!({"channel":"kim","silenced":"0"}));
        assert!(t.lines("kim").iter().all(|l| l.user == "1" && l.id != "99"));
        t.hear(&json!({"channel":"kim","cleared":true}));
        assert!(t.lines("kim").is_empty());
    }

    #[test]
    fn a_touched_message_stays() {
        let mut t = Twitch::default();
        for id in 0..80 {
            say(&mut t, id)
        }
        t.hold("kim", "3");
        for id in 80..100 {
            say(&mut t, id)
        }
        let held = t.held("kim").map(|(l, after)| (l.id.as_str(), after));
        assert_eq!(held, Some(("3", 96)));
        assert!(t.held("nova").is_none());
        // A deleted one lets go, and so does a second touch.
        t.hear(&json!({"channel":"kim","gone":"3"}));
        assert!(t.held.is_none());
        t.hold("kim", "50");
        t.hold("kim", "50");
        assert!(t.held.is_none());
    }
}
