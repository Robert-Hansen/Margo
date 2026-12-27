//! What Margo remembers about a network by itself: which devices the person knows, who lives
//! there, what is on which port, and what it should tell. The console has none of this.
use super::*;
use std::collections::BTreeMap;

/// A phone that sleeps leaves the WiFi for a moment. Only after this long somebody is away, unless
/// the console says when it heard the phone last.
const AWAY: i64 = 5 * 60;
/// The same where the console tells more about its devices.
const SOON: i64 = 2 * 60;
/// How long a door may be open before Margo says so.
const OPEN: i64 = 10 * 60;
/// How many devices that joined are listed.
const MET: usize = 20;
/// Phones may change their address often, so the list has an end.
const KNOWN: usize = 2000;

/// Somebody, by the phone they carry.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Person {
    pub mac: String,
    pub name: String,
    pub home: bool,
    /// Since when they are home or away, once that is known.
    pub at: Option<i64>,
}

/// A device that joined and that the person knows by now.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Met {
    pub name: String,
    pub wifi: bool,
    pub at: i64,
}

/// Something that Margo tells about once it happens.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Tell {
    /// The id of a device, person or sensor.
    pub about: String,
    /// For a temperature, where it begins.
    pub level: Option<f32>,
    pub above: bool,
}

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// The devices that the person knows. None until the first look, when all of them count.
    pub known: Option<Vec<String>>,
    pub met: Vec<Met>,
    pub people: Vec<Person>,
    /// What is on a port, by `port_key`.
    pub ports: BTreeMap<String, String>,
    /// The WiFi for guests. Empty lets Margo find it.
    pub wifi: String,
    pub tells: Vec<Tell>,
    /// The devices that Margo allows again at some time.
    pub blocks: Vec<Blocked>,
}

pub fn port_key(device: &str, port: u64) -> String {
    format!("{device}/{port}")
}

/// A card at the top of the display.
#[derive(Clone, PartialEq, Debug)]
pub struct Alert {
    /// What it is about, so that it can be put away.
    pub id: String,
    pub glyph: &'static str,
    pub title: String,
    pub at: i64,
    /// Water, which cannot wait.
    pub urgent: bool,
}

/// The temperature that is worth telling: warmer for a freezer, colder for a room.
pub fn limit(now: f32) -> (f32, bool) {
    if now < 8. {
        ((now + 3.).ceil(), true)
    } else {
        ((now - 2.).floor(), false)
    }
}

impl Unifi {
    /// Changes what is remembered.
    pub fn keep(&mut self, change: impl FnOnce(&mut Kept)) {
        let old = self.kept.clone();
        change(&mut self.kept);
        self.dirty |= old != self.kept
    }

    /// The devices that the person did not say they know, newest first.
    pub fn strangers(&self) -> Vec<&Client> {
        let Some(known) = &self.kept.known else {
            return Vec::new();
        };
        let all = self.clients.iter().flatten();
        let mut new: Vec<_> = all.filter(|c| !known.contains(&c.mac)).collect();
        new.sort_by_key(|c| std::cmp::Reverse(c.since));
        new
    }

    /// The person says that they know a device.
    pub fn know(&mut self, mac: &str) {
        let all = self.clients.iter().flatten();
        let Some(c) = all.clone().find(|c| c.mac == mac).cloned() else {
            return;
        };
        self.keep(|k| {
            let known = k.known.get_or_insert_default();
            if !known.contains(&c.mac) {
                known.push(c.mac.clone())
            }
            let extra = known.len().saturating_sub(KNOWN);
            known.drain(..extra);
            let at = c.since.unwrap_or_else(now);
            let (name, wifi) = (c.name.clone(), c.wifi);
            k.met.insert(0, Met { name, wifi, at });
            k.met.truncate(MET)
        })
    }

    /// A new list of who is connected.
    pub(crate) fn meet(&mut self) {
        if self.kept.known.is_none()
            && let Some(clients) = &self.clients
        {
            let all = clients.iter().map(|c| c.mac.clone()).collect();
            self.keep(|k| k.known = Some(all))
        }
        self.follow();
    }

    /// Finds out who came and who left. Says whether somebody did.
    pub(crate) fn follow(&mut self) -> bool {
        // The console lists a phone for minutes after it left, so both answers are needed.
        let unsure = self.wants.as_ref().is_some_and(|w| w.traffic) && self.awaits("traffic");
        let Some(clients) = self.clients.as_ref().filter(|_| !unsure) else {
            return false;
        };
        let now = now();
        let steers = self.steers();
        let away = if steers { SOON } else { AWAY };
        let mut moved = Vec::new();
        let mut people = self.kept.people.clone();
        for p in &mut people {
            let talk = self.talk(&p.mac);
            let gone = talk.and_then(|t| t.gone);
            let mut here = clients.iter().find(|c| c.mac == p.mac);
            // One of the two lists lets go of a phone before the other.
            if steers && (talk.is_none() || gone.is_some()) {
                here = None
            }
            let seen = self.last.get(&p.mac).copied().unwrap_or(now);
            let seen = if here.is_some() {
                now
            } else {
                gone.unwrap_or(seen)
            };
            self.last.insert(p.mac.clone(), seen);
            if let Some(c) = here {
                if !p.home {
                    p.home = true;
                    p.at = c.since.or(Some(now));
                    moved.push(p.clone())
                } else if p.at.is_none() {
                    p.at = c.since
                }
            } else if p.home && (gone.is_some() || now - seen >= away) {
                p.home = false;
                p.at = Some(seen);
                moved.push(p.clone())
            }
        }
        if people != self.kept.people {
            self.kept.people = people;
            self.dirty = true
        }
        let news = !moved.is_empty();
        for p in moved {
            if self.forget_tell(&p.mac) {
                let title = if p.home {
                    t!("unifi-came-home", name = p.name)
                } else {
                    t!("unifi-left-home", name = p.name)
                };
                self.alarm(p.mac, "home", title)
            }
        }
        news
    }

    pub fn tells(&self, about: &str) -> bool {
        self.kept.tells.iter().any(|t| t.about == about)
    }

    fn forget_tell(&mut self, about: &str) -> bool {
        let had = self.tells(about);
        self.keep(|k| k.tells.retain(|t| t.about != about));
        had
    }

    /// Asks Margo to tell something, or not to.
    pub fn toggle_tell(&mut self, about: &str) {
        self.told.remove(about);
        if self.forget_tell(about) {
            return;
        }
        let sensor = self.sensors.iter().find(|s| s.id == about);
        let warm = sensor.filter(|s| !s.is_door()).and_then(|s| s.temperature);
        let (level, above) = match warm.map(limit) {
            Some((level, above)) => (Some(level), above),
            None => (None, false),
        };
        let about = about.to_owned();
        self.keep(|k| {
            k.tells.push(Tell {
                about,
                level,
                above,
            })
        })
    }

    fn alarm(&mut self, id: String, glyph: &'static str, title: String) {
        self.alerts.retain(|a| a.id != id);
        self.alerts.push(Alert {
            id,
            glyph,
            title,
            at: now(),
            urgent: false,
        })
    }

    /// Whether a device that was gone is back.
    pub(crate) fn check_gear(&mut self) {
        for g in self.gear.clone().into_iter().flatten() {
            if g.state == State::Online && self.forget_tell(&g.id) {
                let title = t!("unifi-is-back", name = g.name);
                self.alarm(g.id, "wifi", title)
            }
        }
    }

    /// Whether a door is open too long, or a room too cold or warm. Says whether there is news.
    pub(crate) fn check_sensors(&mut self) -> bool {
        let mut news = false;
        for t in self.kept.tells.clone() {
            let Some(s) = self.sensors.iter().find(|s| s.id == t.about).cloned() else {
                continue;
            };
            let wrong = match (t.level, s.temperature) {
                (Some(level), Some(now)) if t.above => now > level,
                (Some(level), Some(now)) => now < level,
                _ => {
                    let since = s.changed.unwrap_or_else(now);
                    s.open == Some(true) && now() - since >= OPEN
                }
            };
            if !wrong {
                self.told.remove(&s.id);
            } else if self.told.insert(s.id.clone()) {
                let title = match s.temperature {
                    Some(degrees) if t.level.is_some() => {
                        t!(
                            "unifi-now-at",
                            name = s.name,
                            degrees = self.degrees(degrees)
                        )
                    }
                    _ => t!("unifi-still-open", name = s.name),
                };
                let glyph = if t.level.is_some() { "temp" } else { "door" };
                self.alarm(s.id, glyph, title);
                news = true
            }
        }
        news
    }

    /// The water that nobody has seen yet.
    pub fn leak(&self) -> Option<&Sensor> {
        let new = |s: &&Sensor| {
            s.leak
                .is_some_and(|at| self.seen.get(&s.id).is_none_or(|seen| *seen < at))
        };
        self.sensors.iter().find(new)
    }

    /// The person saw a card, a ring or water.
    pub fn saw(&mut self, id: &str) {
        self.alerts.retain(|a| a.id != id);
        for r in &mut self.rings {
            r.seen |= r.id == id
        }
        if let Some(at) = self
            .sensors
            .iter()
            .find(|s| s.id == id)
            .and_then(|s| s.leak)
        {
            self.seen.insert(id.into(), at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn there(t: &mut Unifi, macs: &[&str]) {
        let one = |m: &&str| json!({"mac":m,"name":m,"wifi":true,"since":100});
        t.receive(&json!({"clients":macs.iter().map(one).collect::<Vec<_>>()}))
    }

    #[test]
    fn only_later_devices_are_new() {
        let mut t = Unifi::default();
        there(&mut t, &["a", "b"]);
        assert!(t.strangers().is_empty() && t.dirty);
        there(&mut t, &["a", "b", "c"]);
        assert_eq!(t.strangers().len(), 1);
        t.know("c");
        assert!(t.strangers().is_empty());
        assert_eq!(t.kept.met[0].name, "c");
    }

    #[test]
    fn a_sleeping_phone_is_still_home() {
        let mut t = Unifi::default();
        t.kept.people = vec![Person {
            mac: "a".into(),
            name: "Ida".into(),
            ..Default::default()
        }];
        t.toggle_tell("a");
        there(&mut t, &["a"]);
        assert!(t.kept.people[0].home && t.kept.people[0].at == Some(100));
        // It was told once, and that was it.
        assert_eq!(t.alerts.len(), 1);
        assert!(!t.tells("a"));
        there(&mut t, &[]);
        assert!(t.kept.people[0].home);
        t.last.insert("a".into(), now() - AWAY);
        // Nothing new comes from the console, as nobody else came or went.
        t.state = "ready".into();
        assert!(t.tick() && !t.kept.people[0].home);
    }

    #[test]
    fn a_silent_phone_left_although_it_is_listed() {
        let mut t = Unifi::default();
        t.wants = Some(Wants {
            traffic: true,
            ..Default::default()
        });
        t.kept.people = vec![Person {
            mac: "a".into(),
            name: "Ida".into(),
            home: true,
            at: Some(100),
        }];
        t.toggle_tell("a");
        let talk = |gone: Option<i64>| json!({"traffic":[{"mac":"a","gone":gone}]});
        there(&mut t, &["a"]);
        t.receive(&talk(Some(500)));
        assert_eq!(
            (t.kept.people[0].home, t.kept.people[0].at),
            (false, Some(500))
        );
        assert_eq!(t.alerts.len(), 1);
        // The one list forgets it before the other.
        t.receive(&json!({"traffic":[]}));
        assert!(!t.kept.people[0].home);
        // The next list still has it, and after a new start nobody is home for a moment.
        there(&mut t, &["a"]);
        t.rest();
        t.wants = Some(Wants {
            traffic: true,
            ..Default::default()
        });
        there(&mut t, &["a"]);
        assert!(!t.kept.people[0].home);
        t.receive(&talk(None));
        assert!(t.kept.people[0].home);
    }

    #[test]
    fn a_door_is_told_once_until_it_closes() {
        let mut t = Unifi::default();
        let door = |open: bool, ago: i64| {
            json!({"sensors":[{"id":"d","name":"Garage","kind":"garage","open":open,
                "changed":now() - ago}]})
        };
        t.receive(&door(true, 5));
        t.toggle_tell("d");
        t.receive(&door(true, 10));
        assert!(t.alerts.is_empty());
        t.receive(&door(true, OPEN));
        t.receive(&door(true, OPEN + 5));
        assert_eq!(t.alerts.len(), 1);
        t.saw("d");
        t.receive(&door(false, 0));
        t.receive(&door(true, OPEN));
        assert_eq!(t.alerts.len(), 1);
    }

    #[test]
    fn a_freezer_gets_warm_and_a_room_cold() {
        assert_eq!(limit(-18.), (-15., true));
        assert_eq!(limit(19.5), (17., false));
        let mut t = Unifi::default();
        let room = |v: f32| json!({"sensors":[{"id":"r","name":"Room","temperature":v}]});
        t.receive(&room(19.5));
        t.toggle_tell("r");
        t.receive(&room(17.));
        assert!(t.alerts.is_empty());
        t.receive(&room(16.9));
        assert_eq!(t.alerts.len(), 1);
    }

    #[test]
    fn seen_water_is_not_shown_again() {
        let mut t = Unifi::default();
        let wet = |at: i64| json!({"sensors":[{"id":"w","name":"Basement","leak":at}]});
        t.receive(&wet(50));
        assert!(t.leak().is_some());
        t.saw("w");
        t.receive(&wet(50));
        assert!(t.leak().is_none());
        t.receive(&wet(90));
        assert!(t.leak().is_some());
    }

    #[test]
    fn a_device_that_is_back_is_told() {
        let mut t = Unifi::default();
        let gear = |state: &str| json!({"gear":[{"id":"g","name":"Garden","state":state}]});
        t.receive(&gear("offline"));
        t.toggle_tell("g");
        assert!(t.alerts.is_empty());
        t.receive(&gear("online"));
        assert_eq!(t.alerts[0].title, "Garden is back");
    }
}
