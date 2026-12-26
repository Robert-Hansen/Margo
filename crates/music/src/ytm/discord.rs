pub use margo_services_player::ytm::discord::*;

use super::*;

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct Sharing {
    pub enabled: bool,
    pub when_paused: bool,
    pub hide_details: bool,
    pub app_name: String,
    #[serde(flatten)]
    pub card: Card,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Card {
    pub status: String,
    pub lines: [String; 3],
    pub art: bool,
    pub badge: String,
    pub progress: bool,
    pub links: [bool; 2],
    pub art_link: bool,
    pub show_buttons: bool,
    pub buttons: [String; 2],
}

impl Default for Card {
    fn default() -> Self {
        Self {
            status: "line1".into(),
            lines: ["title".into(), "artist".into(), "album".into()],
            art: true,
            badge: "nothing".into(),
            progress: true,
            links: [true, false],
            art_link: false,
            show_buttons: true,
            buttons: ["song".into(), "none".into()],
        }
    }
}

/// Shown after "Listening to" unless the listener picks another name.
pub const NAME: &str = "Music";

impl State {
    pub fn presence_key(&self) -> Option<(u64, bool)> {
        let d = &self.prefs.discord;
        let paused = self.playback == Playback::Paused;
        (d.enabled
            && self.now().is_some()
            && (self.playback == Playback::Playing || paused && d.when_paused))
            .then_some((self.g, paused))
    }

    pub fn sync_presence(&mut self, force: bool) {
        let next = self.presence_key();
        if self.last_presence == next && (!force || next.is_none()) {
            return;
        }
        self.last_presence = next;
        let event = self.presence_event();
        self.send(event)
    }

    pub fn presence_event(&self) -> Value {
        let Some((_, paused)) = self.presence_key() else {
            return json!({"op":"presence"});
        };
        let d = &self.prefs.discord;
        let mut event = json!({"op":"presence","paused":paused,"app":APP_ID,"prefs":d});
        if d.app_name.is_empty() {
            event["prefs"]["app_name"] = json!(NAME);
        }
        if !d.hide_details {
            event["track"] = json!(self.now());
            event["ms"] = json!(self.time_ms());
        }
        event
    }
}
