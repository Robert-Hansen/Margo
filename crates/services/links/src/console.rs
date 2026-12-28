//! How the hub keeps a UniFi console connected. What is known about it is in the crate `unifi`.
use super::links::{Hub, remember, stored};
use super::unifi::{Kept, Unifi, Wants};
use super::used::Service;
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};

/// The entry of what Margo remembers in the file with connections.
const NAME: &str = "unifi";

impl Hub {
    /// Tells the helper program what the screens need of the console now.
    pub(crate) fn tell_unifi(&mut self) {
        // An attempt goes its own way.
        if self.trying() == Some(Service::Unifi) || self.home == self.unifi.wants {
            return;
        }
        let new = self.home.clone();
        match (&self.unifi.wants, &new) {
            (_, None) => {
                self.unifi.rest();
                self.to_unifi(json!({"op":"close"}))
            }
            (None, Some(wants)) => {
                self.unifi.state.clear();
                self.to_unifi(json!({"op":"open","wants":wants}))
            }
            (Some(_), Some(wants)) => self.to_unifi(json!({"op":"wants","wants":wants})),
        }
        self.unifi.wants = new
    }

    /// An order for the console.
    pub fn to_unifi(&mut self, mut order: Value) {
        order["to"] = json!("unifi");
        self.send(order)
    }

    pub(crate) fn enter_unifi(&mut self, number: u64, address: &str, key: &str) {
        self.unifi.rest();
        let wants = self.home.clone().unwrap_or_default();
        self.to_unifi(json!({"op":"connect","try":number,"host":address,"key":key,"wants":wants}));
        self.unifi.wants = Some(wants)
    }

    /// Ends what goes on. Whatever the screens need connects again from the start.
    pub(crate) fn leave_unifi(&mut self, op: &str) {
        self.unifi.rest();
        self.to_unifi(json!({"op":op}))
    }

    /// Another console, or none, knows other people and devices.
    pub(crate) fn forget_unifi(&mut self) {
        self.unifi = Unifi::default();
        self.unifi.dirty = true;
        self.keep_unifi();
        self.leave_unifi("forget")
    }

    /// Reads what Margo remembers about the home.
    pub fn recall_unifi(&mut self) {
        if let Some(kept) = stored().and_then(|all| Kept::deserialize(&all[NAME]).ok()) {
            self.unifi.kept = kept
        }
    }

    /// Saves it, if something changed.
    pub fn keep_unifi(&mut self) {
        if std::mem::take(&mut self.unifi.dirty) {
            let kept = serde_json::to_value(&self.unifi.kept).unwrap_or_default();
            // It is tried again with the next change.
            self.unifi.dirty = !remember(NAME, kept)
        }
    }

    /// What the page of the service shows as its address.
    pub fn console(&self) -> &str {
        self.unifi.console.address.trim_start_matches("https://")
    }
}

/// How the settings describe the state.
pub(crate) fn state(t: &Unifi) -> (&str, &str) {
    match t.state.as_str() {
        "ready" => (t!("common-connected"), t.console.address.as_str()),
        "refused" => (t!("unifi-key-refused"), t!("unifi-key-refused-help")),
        "changed" => (t!("unifi-changed"), t!("unifi-changed-help")),
        "old" => (t!("unifi-old"), t!("unifi-old-help")),
        "lost" => (t!("common-not-found"), t!("unifi-lost-help")),
        "stopped" => (t!("common-not-running"), t!("unifi-lost-help")),
        "locked" => (t!("common-unavailable"), t!("player-lights-locked")),
        _ => (t!("common-connecting"), ""),
    }
}

/// What a widget needs beside what its kind always does.
#[derive(Default)]
pub struct Look<'a> {
    pub kind: usize,
    pub id: u64,
    /// The switch or camera that was chosen for it.
    pub chosen: &'a str,
    /// Whether it is in view.
    pub here: bool,
    /// How many pictures it has room for.
    pub pictures: usize,
}

impl Hub {
    /// Adds what one widget needs. Hidden ones only listen for what somebody would miss.
    pub fn wish(&self, wants: &mut Wants, look: &Look) {
        let t = &self.unifi;
        let open = t.open.get(&look.id);
        let here = look.here;
        let tells = !t.kept.tells.is_empty();
        match look.kind {
            kinds::UNIFI_INTERNET => {
                // The graph would have a hole.
                wants.flow = true;
                wants.clients |= here
            }
            kinds::UNIFI_EQUIPMENT => {
                wants.gear |= here || tells || !t.restarting().is_empty();
                wants.clients |= here;
                if let Some(unifi::Open::Gear(id)) = open.filter(|_| here) {
                    wants.one = Some(id.clone())
                }
            }
            kinds::UNIFI_DEVICES => {
                // Its graphs would have a hole.
                wants.traffic = true;
                wants.clients |= here;
                wants.blocked |= here;
                wants.gear |= here
            }
            kinds::UNIFI_NEW => {
                wants.clients = true;
                wants.gear |= here
            }
            kinds::UNIFI_GUEST if here => wants.wifi = Some(t.kept.wifi.clone()),
            kinds::UNIFI_PORTS if here => {
                wants.gear = true;
                wants.clients = true;
                wants.traffic = true;
                wants.blocked = true;
                if let Some(g) = t.switch_of(look.chosen) {
                    wants.ports.push(g.id.clone())
                }
            }
            kinds::UNIFI_BELL => {
                wants.events = true;
                wants.cameras = true;
                if let Some(door) = t.door().filter(|_| here && look.pictures > 0) {
                    wants.stills.push(door.id.clone())
                }
            }
            kinds::UNIFI_CAMERAS if here => {
                wants.events = true;
                wants.cameras = true;
                if let Some(unifi::Open::Camera(id)) = open {
                    wants.stills.push(id.clone())
                } else {
                    let all = t.cameras_of(look.chosen).into_iter().filter(|c| c.online);
                    let ids = all.take(look.pictures).map(|c| c.id.clone());
                    wants.stills.extend(ids)
                }
            }
            kinds::UNIFI_HOME => {
                // Whoever leaves meanwhile would be missed.
                wants.clients = true;
                wants.traffic = true;
                wants.gear |= here
            }
            kinds::UNIFI_ROOMS => wants.sensors = true,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attempt::{Fault, Fields, Step};
    use crate::links::tests::LOG;

    fn ops(hub: &Hub) -> Vec<&str> {
        hub.orders.iter().filter_map(|o| o["op"].as_str()).collect()
    }

    fn fields() -> Fields {
        Fields {
            address: "192.168.1.1".into(),
            secret: "key".into(),
        }
    }

    #[test]
    fn only_changes_are_told() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.tell_unifi();
        assert!(hub.orders.is_empty());
        hub.home = Some(Wants::default());
        hub.tell_unifi();
        hub.tell_unifi();
        hub.home = Some(Wants {
            gear: true,
            ..Default::default()
        });
        hub.tell_unifi();
        hub.home = None;
        hub.tell_unifi();
        assert_eq!(ops(&hub), ["open", "wants", "close"]);
    }

    #[test]
    fn a_first_connection_needs_both_fields() {
        let mut hub = Hub::default();
        for (address, secret, why) in [
            ("", "key", Fault::Address),
            ("192.168.1.1", "", Fault::Token),
        ] {
            let fields = Fields {
                address: address.into(),
                secret: secret.into(),
            };
            assert_eq!(hub.attempt(Service::Unifi, fields), Err(why));
        }
    }

    #[test]
    fn the_key_is_kept_once_the_console_answers() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Service::Unifi, fields()).unwrap();
        hub.receive(&json!({"unifi":{"state":"ready"},"try":1}));
        assert!(hub.used.on(Service::Unifi) && hub.attempt.is_none());
        assert_eq!(ops(&hub), ["connect", "keep"]);
    }

    #[test]
    fn a_failure_says_what_to_change() {
        let _turn = LOG.lock();
        for (state, why) in [
            ("address", Fault::Address),
            ("refused", Fault::Token),
            ("old", Fault::Old),
            ("lost", Fault::Lost),
        ] {
            let mut hub = Hub::default();
            hub.attempt(Service::Unifi, fields()).unwrap();
            hub.receive(&json!({"unifi":{"state":state},"try":1}));
            assert_eq!(hub.attempt.as_ref().unwrap().step, Step::Failed(why));
            assert_eq!(ops(&hub), ["connect", "close"]);
        }
    }

    #[test]
    fn removing_forgets_the_people_too() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            unifi: Unifi::sample(),
            ..Default::default()
        };
        hub.used.add(Service::Unifi);
        assert!(hub.remove(Service::Unifi));
        assert_eq!(ops(&hub), ["forget"]);
        assert_eq!(hub.unifi.kept, Kept::default());
        assert!(hub.unifi.rings.is_empty());
    }

    #[test]
    fn hidden_widgets_only_listen() {
        let hub = Hub::sample();
        let wish = |kind, here| {
            let mut wants = Wants::default();
            let look = Look {
                kind,
                here,
                pictures: 2,
                ..Default::default()
            };
            hub.wish(&mut wants, &look);
            wants
        };
        for kind in [
            kinds::UNIFI_EQUIPMENT,
            kinds::UNIFI_GUEST,
            kinds::UNIFI_PORTS,
            kinds::UNIFI_CAMERAS,
        ] {
            assert_eq!(wish(kind, false), Wants::default(), "{kind}");
            assert_ne!(wish(kind, true), Wants::default(), "{kind}");
        }
        let bell = wish(kinds::UNIFI_BELL, false);
        assert!(bell.events && bell.stills.is_empty());
        assert_eq!(wish(kinds::UNIFI_BELL, true).stills, ["front"]);
        assert_eq!(wish(kinds::UNIFI_CAMERAS, true).stills.len(), 2);
        assert_eq!(wish(kinds::UNIFI_PORTS, true).ports, ["switch"]);
    }
}
