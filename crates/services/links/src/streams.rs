//! How the hub keeps Twitch connected. What is known about it is in the crate `twitch`.
use super::links::{AWAY, Hub};
use super::twitch::{self, Twitch};
use super::used::Service;
use super::*;
use serde_json::{Value, json};

impl Hub {
    /// Whether a chat is needed now, when somebody can see it or not.
    pub fn follows(&mut self, chat: &twitch::Kept, visible: bool) -> bool {
        let now = Instant::now();
        let seen = self.seen.entry(chat.channel.clone()).or_insert(now);
        if visible {
            *seen = now
        }
        seen.elapsed() < AWAY || self.twitch.goes_on(chat)
    }

    /// Tells the helper program what the screens need of Twitch now.
    pub(crate) fn tell_twitch(&mut self) {
        // An attempt goes its own way.
        if self.trying() == Some(Service::Twitch) || self.streams == self.twitch.wants {
            return;
        }
        let new = self.streams.clone();
        match (&self.twitch.wants, &new) {
            (_, None) => {
                self.twitch.rest();
                self.to_twitch(json!({"op":"close"}))
            }
            (None, Some(wants)) => {
                self.twitch.state.clear();
                self.to_twitch(json!({"op":"open","wants":wants}))
            }
            (Some(_), Some(wants)) => self.to_twitch(json!({"op":"wants","wants":wants})),
        }
        self.twitch.wants = new
    }

    /// An order for Twitch.
    pub fn to_twitch(&mut self, mut order: Value) {
        order["to"] = json!("twitch");
        order["app"] = json!(twitch::app());
        self.send(order)
    }

    /// Asks the person to sign in on the page of Twitch.
    pub(crate) fn enter_twitch(&mut self, number: u64) {
        self.twitch.rest();
        let wants = self.streams.clone().unwrap_or_default();
        self.to_twitch(json!({"op":"connect","try":number,"wants":wants}));
        self.twitch.wants = Some(wants)
    }

    /// Ends what goes on. Whatever the screens need connects again from the start.
    pub(crate) fn leave_twitch(&mut self, op: &str) {
        self.twitch.rest();
        self.to_twitch(json!({"op":op}))
    }
}

/// How the settings describe the state.
pub(crate) fn state(t: &Twitch) -> (&str, &str) {
    match t.state.as_str() {
        "ready" => (t!("common-connected"), t.me.name.as_str()),
        "expired" => (t!("twitch-signed-out"), t!("twitch-sign-in-again")),
        "lost" => (t!("common-not-found"), t!("twitch-lost-help")),
        "stopped" => (t!("common-not-running"), t!("twitch-lost-help")),
        "locked" => (t!("common-unavailable"), t!("player-lights-locked")),
        _ => (t!("common-connecting"), ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attempt::{Fault, Fields, Step};
    use crate::links::tests::LOG;
    use crate::twitch::Wants;

    fn ops(hub: &Hub) -> Vec<&str> {
        hub.orders.iter().filter_map(|o| o["op"].as_str()).collect()
    }

    #[test]
    fn only_changes_are_told() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.tell_twitch();
        assert!(hub.orders.is_empty());
        hub.streams = Some(Wants::default());
        hub.tell_twitch();
        hub.tell_twitch();
        hub.streams = Some(Wants {
            live: true,
            ..Default::default()
        });
        hub.tell_twitch();
        hub.streams = None;
        hub.tell_twitch();
        assert_eq!(ops(&hub), ["open", "wants", "close"]);
        let ours = |o: &Value| o["to"] == "twitch" && o["app"] == "test";
        assert!(hub.orders.iter().all(ours));
    }

    #[test]
    fn signing_in_shows_a_code_first() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Service::Twitch, Fields::default()).unwrap();
        // What the screens need waits until the attempt is over.
        hub.streams = Some(Wants::default());
        hub.tell_twitch();
        assert_eq!(ops(&hub), ["connect"]);
        let mut hear = |state: &str| {
            let part = json!({"state":state,"code":"ABCD"});
            hub.receive(&json!({"twitch":part,"try":hub.attempts}));
            hub.attempt.as_ref().map(|a| a.step)
        };
        assert_eq!(hear("code"), Some(Step::Authorize));
        assert_eq!(hear("ready"), None);
        assert!(hub.used.on(Service::Twitch) && hub.twitch.ready());
    }

    #[test]
    fn a_refusal_goes_back_to_what_worked() {
        let _turn = LOG.lock();
        for (state, why) in [
            ("denied", Fault::Denied),
            ("late", Fault::Late),
            ("lost", Fault::Lost),
        ] {
            let mut hub = Hub::default();
            hub.used.add(Service::Twitch);
            hub.streams = Some(Wants::default());
            hub.attempt(Service::Twitch, Fields::default()).unwrap();
            hub.receive(&json!({"twitch":{"state":state},"try":1}));
            assert_eq!(hub.attempt.as_ref().unwrap().step, Step::Failed(why));
            hub.tell_twitch();
            assert_eq!(ops(&hub), ["connect", "close", "open"]);
        }
    }

    #[test]
    fn removing_gives_the_permission_back() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            twitch: Twitch::sample(),
            ..Default::default()
        };
        hub.used.add(Service::Twitch);
        assert!(hub.remove(Service::Twitch));
        assert_eq!(ops(&hub), ["forget"]);
        assert!(hub.twitch.me.id.is_empty() && hub.leaves(|s| s == Service::Twitch));
    }
}
