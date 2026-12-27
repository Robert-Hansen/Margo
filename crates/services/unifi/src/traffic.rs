//! What every device does in the network, which ones are blocked, and what is on a port.
use super::*;
use std::collections::HashSet as Set;

/// How long the console may take to do what it was asked for.
const WISH: i64 = 30;
/// How far back the graph of a device goes.
const HOUR: i64 = 60 * 60;

/// What one device does now.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Talk {
    pub mac: String,
    /// In megabits a second. The console does not know it of every device.
    pub down: Option<f32>,
    pub up: Option<f32>,
    /// The bytes since it connected.
    pub used: Option<u64>,
    /// The name of its WiFi. Empty on a cable.
    pub wifi: String,
    pub net: String,
    /// The device and port it is connected to.
    pub at: Option<String>,
    pub port: Option<u64>,
    /// In dBm, so closer to zero is better.
    pub signal: Option<f32>,
    /// Whether Margo runs on it.
    pub me: bool,
    /// When it was heard last, once it is silent. The console lists it for minutes more.
    pub gone: Option<i64>,
}

/// A device of UniFi that hangs on a port of another one.
#[derive(Clone, Default, PartialEq, Debug, Deserialize)]
#[serde(default)]
pub struct Uplink {
    pub at: String,
    pub port: u64,
    pub name: String,
}

/// What is on a port of a switch.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Plugged {
    /// What the person called it, or else the one device that is really there.
    pub name: Option<String>,
    /// That device, where others are inside it.
    pub host: Option<String>,
    /// Every device behind this port.
    pub macs: Vec<String>,
}

/// A device that may not use the network.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Blocked {
    pub mac: String,
    pub name: String,
    /// When Margo allows it again. The console itself knows no end.
    pub until: Option<i64>,
}

/// Which devices a widget lists.
#[derive(Clone, Default, PartialEq, Debug)]
pub enum Filter {
    #[default]
    All,
    /// The name of a WiFi. Empty means any.
    Wifi(String),
    /// The name of a network.
    Net(String),
    Cable,
    Blocked,
}

/// Everything about the devices beside their names.
#[derive(Clone, Default)]
pub struct Traffic {
    /// None until it was read.
    pub talks: Option<HashMap<String, Talk>>,
    pub uplinks: Vec<Uplink>,
    pub(crate) blocked: Option<Vec<Blocked>>,
    /// The last hour of each device, one entry a minute: when, down and up.
    pub(crate) trails: HashMap<String, Vec<(i64, f32, f32)>>,
    /// The minute of the newest entry.
    pub(crate) minute: i64,
    /// What was asked for and when, until the console says the same: blocked or not.
    pub(crate) wished: HashMap<String, (bool, i64)>,
}

impl Traffic {
    /// What outlives the connection.
    pub(crate) fn rest(&mut self) -> Self {
        Self {
            trails: std::mem::take(&mut self.trails),
            minute: self.minute,
            ..Default::default()
        }
    }

    pub(crate) fn hear(&mut self, all: Vec<Talk>) {
        let first = self.talks.is_none();
        self.talks = Some(all.into_iter().map(|t| (t.mac.clone(), t)).collect());
        if first {
            self.note(now())
        }
    }

    /// Adds an entry to each graph, once a minute.
    pub(crate) fn note(&mut self, now: i64) {
        let Some(talks) = &self.talks else { return };
        if now / 60 == self.minute {
            return;
        }
        self.minute = now / 60;
        for t in talks.values().filter(|t| t.gone.is_none()) {
            let point = (now, t.down.unwrap_or(0.), t.up.unwrap_or(0.));
            self.trails.entry(t.mac.clone()).or_default().push(point)
        }
        self.trails.retain(|_, all| {
            all.retain(|p| now - p.0 < HOUR);
            !all.is_empty()
        })
    }
}

impl Unifi {
    pub fn talk(&self, mac: &str) -> Option<&Talk> {
        self.traffic.talks.as_ref()?.get(mac)
    }

    /// The last hour of a device.
    pub fn trail(&self, mac: &str) -> &[(i64, f32, f32)] {
        self.traffic.trails.get(mac).map_or(&[], Vec::as_slice)
    }

    /// Whether this console lets Margo look into its devices, block them and put them off.
    pub fn steers(&self) -> bool {
        self.traffic.talks.is_some() && !self.none.contains("traffic")
    }

    pub fn is_blocked(&self, mac: &str) -> bool {
        match self.traffic.wished.get(mac) {
            Some((yes, _)) => *yes,
            None => self.traffic.blocked.iter().flatten().any(|b| b.mac == mac),
        }
    }

    /// Everything that is blocked, with the end of those that Margo allows again.
    pub fn blocked(&self) -> Vec<Blocked> {
        let mut all: Vec<_> = self.traffic.blocked.iter().flatten().cloned().collect();
        for b in &self.kept.blocks {
            match all.iter_mut().find(|a| a.mac == b.mac) {
                Some(a) => *a = b.clone(),
                None => all.push(b.clone()),
            }
        }
        all.retain(|b| self.is_blocked(&b.mac));
        all.sort_by_key(|b| b.name.to_lowercase());
        all
    }

    /// The person blocks a device, for good or until a moment.
    pub fn block(&mut self, mac: &str, name: &str, until: Option<i64>) {
        let block = Blocked {
            mac: mac.into(),
            name: name.into(),
            until,
        };
        self.traffic.wished.insert(mac.into(), (true, now()));
        let known = self.traffic.blocked.get_or_insert_default();
        known.retain(|b| b.mac != mac);
        known.push(Blocked {
            until: None,
            ..block.clone()
        });
        self.keep(|k| {
            k.blocks.retain(|b| b.mac != mac);
            if until.is_some() {
                k.blocks.push(block)
            }
        })
    }

    pub fn allow(&mut self, mac: &str) {
        self.traffic.wished.insert(mac.into(), (false, now()));
    }

    /// Those whose time is over. They are asked for again until the console allowed them.
    pub fn due(&mut self) -> Vec<String> {
        if !self.ready() || self.traffic.blocked.is_none() {
            return Vec::new();
        }
        let over = |b: &&Blocked| b.until.is_some_and(|at| at <= now());
        let all = self.kept.blocks.iter().filter(over);
        let all = all.filter(|b| !self.traffic.wished.contains_key(&b.mac));
        let all: Vec<_> = all.map(|b| b.mac.clone()).collect();
        for mac in &all {
            self.allow(mac)
        }
        all
    }

    /// What the console says is blocked now.
    pub(crate) fn hear_blocked(&mut self, all: Vec<Blocked>) {
        let has: Set<_> = all.iter().map(|b| b.mac.clone()).collect();
        let wished = &mut self.traffic.wished;
        wished.retain(|mac, (yes, _)| has.contains(mac) != *yes);
        let waits: Set<_> = wished
            .iter()
            .filter(|w| w.1.0)
            .map(|w| w.0.clone())
            .collect();
        self.traffic.blocked = Some(all);
        // Somebody may have allowed it in UniFi.
        self.keep(|k| {
            k.blocks
                .retain(|b| has.contains(&b.mac) || waits.contains(&b.mac))
        })
    }

    /// Lets go of what the console did not do in time. Says whether something changed.
    pub(crate) fn forget_wishes(&mut self) -> bool {
        let wished = &mut self.traffic.wished;
        let before = wished.len();
        wished.retain(|_, (_, at)| now() - *at < WISH);
        before != wished.len()
    }

    /// The console refused.
    pub(crate) fn unwish(&mut self, mac: &str) {
        if let Some((true, _)) = self.traffic.wished.remove(mac) {
            if let Some(all) = &mut self.traffic.blocked {
                all.retain(|b| b.mac != mac)
            }
            self.keep(|k| k.blocks.retain(|b| b.mac != mac))
        }
    }

    /// What is on a port. A computer may have many others in it.
    pub fn on_port(&self, device: &str, port: u64) -> Plugged {
        let here = |at: &str, on: u64| at == device && on == port;
        let written = self.kept.ports.get(&port_key(device, port)).cloned();
        let up = self.traffic.uplinks.iter().find(|u| here(&u.at, u.port));
        if let Some(up) = up {
            // What hangs behind another device is not on this port itself.
            return Plugged {
                name: written.or_else(|| Some(up.name.clone())),
                ..Default::default()
            };
        }
        let on = |c: &&Client| {
            let talk = self.talk(&c.mac).filter(|t| t.gone.is_none());
            talk.is_some_and(|t| here(t.at.as_deref().unwrap_or(""), t.port.unwrap_or(0)))
        };
        let all: Vec<_> = self.clients.iter().flatten().filter(on).collect();
        let mut real = all.iter().filter(|c| all.len() == 1 || !is_virtual(&c.mac));
        // Two real ones hang on a switch that UniFi does not know.
        let host = real.next().filter(|_| real.next().is_none());
        let named = host.filter(|c| !c.name.is_empty());
        Plugged {
            name: written.or_else(|| named.map(|c| c.name.clone())),
            host: host.map(|c| c.mac.clone()),
            macs: all.iter().map(|c| c.mac.clone()).collect(),
        }
    }
}

/// Whether a device is a machine inside another computer: the makers of such programs have
/// addresses of their own, and others make one up, which the second bit says.
fn is_virtual(mac: &str) -> bool {
    // Proxmox, VMware twice, VirtualBox and Hyper-V.
    const MAKERS: [&str; 5] = ["bc:24:11", "00:50:56", "00:0c:29", "08:00:27", "00:15:5d"];
    let first = mac.get(..2).and_then(|v| u8::from_str_radix(v, 16).ok());
    first.is_some_and(|v| v & 2 != 0) || MAKERS.iter().any(|m| mac.starts_with(m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ready() -> Unifi {
        let mut t = Unifi::default();
        t.receive(&json!({"state":"ready","blocked":[],"traffic":[{"mac":"a","down":4.0}]}));
        t
    }

    #[test]
    fn a_block_shows_at_once_and_may_be_refused() {
        let mut t = ready();
        t.block("a", "Tablet", Some(now() + 60));
        // An answer from before the order.
        t.receive(&json!({"blocked":[]}));
        assert!(t.is_blocked("a") && t.blocked().len() == 1 && t.kept.blocks.len() == 1);
        t.receive(&json!({"undo":"a"}));
        assert!(!t.is_blocked("a") && t.kept.blocks.is_empty());
    }

    #[test]
    fn a_block_ends_when_its_time_is_over() {
        let mut t = ready();
        t.block("a", "Tablet", Some(now() - 1));
        t.receive(&json!({"blocked":[{"mac":"a","name":"Tablet"}]}));
        assert_eq!(t.due(), ["a"]);
        assert!(t.due().is_empty(), "it is asked for once");
        // The console did not do it, so it is tried again.
        t.traffic.wished.get_mut("a").unwrap().1 -= WISH;
        assert!(t.forget_wishes());
        assert_eq!(t.due(), ["a"]);
        t.receive(&json!({"blocked":[]}));
        assert!(t.kept.blocks.is_empty() && t.blocked().is_empty());
        // One without an end stays.
        t.block("a", "Tablet", None);
        t.receive(&json!({"blocked":[{"mac":"a","name":"Tablet"}]}));
        assert!(t.due().is_empty() && t.is_blocked("a"));
    }

    #[test]
    fn a_graph_has_one_entry_a_minute_and_an_hour() {
        let mut t = ready();
        assert_eq!(t.trail("a").len(), 1);
        let start = now();
        for i in 0..200 {
            t.traffic.note(start + i * 30)
        }
        assert!((59..=61).contains(&t.trail("a").len()));
        t.rest();
        assert!(t.talk("a").is_none() && !t.trail("a").is_empty());
    }

    #[test]
    fn a_port_is_named_by_hand_or_by_what_is_on_it() {
        let mut t = Unifi::default();
        t.receive(&json!({
            "clients":[{"mac":"a","name":"Tv"},{"mac":"b","name":"Pc"},{"mac":"c","name":"Lamp"}],
            "traffic":[{"mac":"a","at":"sw","port":3},{"mac":"b","at":"sw","port":3},
                {"mac":"c","at":"sw","port":4}],
            "uplinks":[{"at":"sw","port":4,"name":"Garden"}]}));
        let name = |t: &Unifi, port| t.on_port("sw", port).name;
        assert_eq!((name(&t, 3), t.on_port("sw", 3).macs.len()), (None, 2));
        assert_eq!(name(&t, 4).as_deref(), Some("Garden"));
        assert_eq!(t.on_port("sw", 5), Plugged::default());
        t.keep(|k| {
            k.ports.insert(port_key("sw", 3), "Desk".into());
        });
        assert_eq!(name(&t, 3).as_deref(), Some("Desk"));
    }

    #[test]
    fn a_computer_stands_for_those_inside_it() {
        let macs = [
            "bc:24:11:00:00:01",
            "70:85:c0:00:00:01",
            "52:54:00:00:00:01",
        ];
        let mut t = Unifi::default();
        let client = |m: &&str| json!({"mac":m,"name":m});
        let talk = |m: &&str| json!({"mac":m,"at":"sw","port":3});
        t.receive(
            &json!({"clients":macs.iter().map(client).collect::<Vec<_>>(),
            "traffic":macs.iter().map(talk).collect::<Vec<_>>()}),
        );
        let on = t.on_port("sw", 3);
        assert_eq!((on.name.as_deref(), on.macs.len()), (Some(macs[1]), 3));
        assert_eq!(on.host.as_deref(), Some(macs[1]));
    }
}
