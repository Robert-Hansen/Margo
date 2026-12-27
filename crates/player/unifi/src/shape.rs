//! Turns what a console answers into what the app shows. Nothing here talks to anybody, so it can
//! be tested without a console.
use crate::api::{now, time};
use serde_json::{Value, json};

/// A WiFi device is heard every half minute, even while it sleeps. After this long it is gone,
/// although the console lists it for minutes more.
const QUIET: i64 = 2 * 60;
/// How long one point of the graph is, in seconds. Consoles have new speeds about that often.
const PART: i64 = 20;
/// How many points an hour has.
const TRAIL: i64 = 60 * 60 / PART;
/// What the codes of Margo are called in the list of the console.
pub const NAME: &str = "Margo";

pub fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn has(v: &Value, what: &str) -> bool {
    match v {
        Value::Array(all) => all.iter().any(|x| x == what),
        Value::Object(all) => all.contains_key(what),
        _ => false,
    }
}

/// One device of the network. A gateway often is a switch and a WiFi point too.
pub fn gear(v: &Value) -> Value {
    let part = &v["features"];
    let kinds = [
        ("gateway", "gateway"),
        ("switching", "switch"),
        ("accessPoint", "wifi"),
    ];
    let kind = kinds.iter().find(|(name, _)| has(part, name));
    let state = match text(&v["state"]) {
        "ONLINE" => "online",
        "OFFLINE" | "CONNECTION_INTERRUPTED" | "ISOLATED" => "offline",
        _ => "busy",
    };
    let names = [&v["name"], &v["model"]].map(text);
    let name = names.iter().find(|n| !n.is_empty()).copied();
    json!({"id":v["id"],"name":name.unwrap_or("UniFi"),"kind":kind.map_or("other", |k| k.1),
        "state":state,"ports":has(part, "switching")})
}

/// The words in the models of gateways: Dream Machine, Dream Router, Cloud Gateway and so on.
const GATEWAYS: [&str; 10] = [
    "UDM", "UDR", "UDW", "UCG", "UXG", "USG", "UX", "EFG", "DREAM", "GATEWAY",
];

/// Which device is the gateway, where none says so: by its model, or because the console
/// itself or the internet is at its address.
pub fn gateway(all: &[Value], console: &str) -> Option<usize> {
    let model = |v: &Value| {
        let model = text(&v["model"]).to_uppercase();
        let mut words = model.split(|c: char| !c.is_alphanumeric());
        words.any(|w| {
            GATEWAYS
                .iter()
                .any(|g| w == *g || g.len() == 3 && w.starts_with(g))
        })
    };
    let host = console.trim_start_matches("https://");
    let host = host.split(':').next().unwrap_or_default();
    let here = |v: &Value| !host.is_empty() && v["ipAddress"] == host;
    let outside = |v: &Value| {
        let ip = text(&v["ipAddress"]).parse::<std::net::Ipv4Addr>();
        ip.is_ok_and(|ip| !ip.is_private() && !ip.is_link_local() && !ip.is_unspecified())
    };
    let find = |f: &dyn Fn(&Value) -> bool| all.iter().position(f);
    find(&model)
        .or_else(|| find(&here))
        .or_else(|| find(&outside))
}

/// Somebody or something in the network. None for connections from outside.
pub fn client(v: &Value) -> Option<Value> {
    let mac = v["macAddress"].as_str()?.to_lowercase();
    let name = text(&v["name"]);
    let name = if name.eq_ignore_ascii_case(&mac) {
        ""
    } else {
        name
    };
    Some(
        json!({"mac":mac,"name":name,"wifi":v["type"] == "WIRELESS","at":v["uplinkDeviceId"],
        "ip":text(&v["ipAddress"]),"since":time(&v["connectedAt"])}),
    )
}

/// Megabits with the thousandths that a slow device needs.
pub fn round(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}

/// When a device was heard, and the bytes that it got and sent until then.
pub fn counts(v: &Value) -> Option<(i64, [f64; 2])> {
    let [down, up] = if v["is_wired"] == true {
        ["wired-tx_bytes", "wired-rx_bytes"]
    } else {
        ["tx_bytes", "rx_bytes"]
    };
    Some((
        v["last_seen"].as_i64()?,
        [v[down].as_f64()?, v[up].as_f64()?],
    ))
}

/// What a device does, from the inner interface. The console counts from its own side, so what it
/// sends is what the device gets. `newest` is when it heard any device last.
pub fn talk(v: &Value, newest: i64) -> Option<Value> {
    let mac = v["mac"].as_str()?.to_lowercase();
    let cable = v["is_wired"] == true;
    let count = |key: &str| {
        if cable {
            v[format!("wired-{key}")].as_f64()
        } else {
            v[key].as_f64()
        }
    };
    let speed = |key: &str| count(key).map(|v| round(v * 8. / 1e6));
    let used = match (count("tx_bytes"), count("rx_bytes")) {
        (None, None) => None,
        (a, b) => Some((a.unwrap_or(0.) + b.unwrap_or(0.)) as u64),
    };
    let silent = v["last_seen"].as_i64().map_or(0, |at| newest - at);
    // One on a cable may say nothing for long.
    let gone = (!cable && silent >= QUIET).then(|| now() - silent);
    Some(
        json!({"mac":mac,"down":speed("tx_bytes-r"),"up":speed("rx_bytes-r"),"used":used,
        "wifi":if cable { "" } else { text(&v["essid"]) },"net":text(&v["network"]),
        "port":v["sw_port"].as_u64().filter(|_| cable),
        "signal":v["signal"].as_f64().filter(|_| !cable),"gone":gone}),
    )
}

/// A device that may not use the network.
pub fn blocked(v: &Value) -> Option<Value> {
    let mac = v["mac"].as_str().filter(|_| v["blocked"] == true)?;
    let names = [&v["name"], &v["hostname"]].map(text);
    let name = names.iter().find(|n| !n.is_empty()).copied();
    Some(json!({"mac":mac.to_lowercase(),"name":name.unwrap_or_default()}))
}

pub fn ports(v: &Value) -> Vec<Value> {
    let all = v["interfaces"]["ports"].as_array().into_iter().flatten();
    all.map(|p| {
        let up = p["state"] == "UP";
        let speed = p["speedMbps"].as_u64().filter(|_| up);
        json!({"number":p["idx"],"up":up,"speed":speed,
            "poe":p["poe"]["enabled"] == true,"power":p["poe"]["state"] == "UP"})
    })
    .collect()
}

/// How a device does. The moment it started does not change with every answer.
pub fn stats(id: &str, v: &Value) -> Value {
    let since = v["uptimeSec"].as_i64().map(|s| (now() - s) / 60 * 60);
    let percent = |key: &str| v[key].as_f64().map(f64::round);
    json!({"id":id,"since":since,"cpu":percent("cpuUtilizationPct"),
        "memory":percent("memoryUtilizationPct")})
}

pub fn sensor(v: &Value) -> Value {
    // Older consoles do not say what a sensor can do.
    let can = |what: &str| v["featureFlags"].is_null() || has(&v["featureFlags"], what);
    let value = |what: &str| {
        let value = v["stats"][what]["value"].as_f64().filter(|_| can(what));
        value.map(|v| (v * 10.).round() / 10.)
    };
    let leak = time(&v["leakDetectedAt"]).or_else(|| time(&v["externalLeakDetectedAt"]));
    json!({"id":v["id"],"name":text(&v["name"]),"kind":text(&v["mountType"]),
        "online":v["state"] != "DISCONNECTED",
        "temperature":value("temperature"),"humidity":value("humidity"),
        "open":v["isOpened"],"changed":time(&v["openStatusChangedAt"]),"leak":leak,
        "battery":v["batteryStatus"]["percentage"],"low":v["batteryStatus"]["isLow"] == true})
}

/// A camera, with the lamp that belongs to it.
pub fn camera(v: &Value, lights: &[Value]) -> Value {
    let light = lights.iter().find(|l| l["camera"] == v["id"]);
    let lit = light.is_some_and(|l| l["isLightOn"] == true || l["isLightForceEnabled"] == true);
    json!({"id":v["id"],"name":text(&v["name"]),"online":v["state"] == "CONNECTED",
        "bell":text(&v["type"]).to_lowercase().contains("doorbell"),
        "light":light.map(|l| &l["id"]),"lit":lit})
}

/// Whether a WiFi is for guests, as far as its name tells.
pub fn for_guests(name: &str) -> bool {
    let name = name.to_lowercase();
    let words = ["guest", "gæst", "gaest", "gäst", "gast"];
    words.iter().any(|w| name.contains(w))
}

/// The newest guest code that still works. Only those from Margo, as others were made for
/// somebody else.
pub fn code(all: &[Value]) -> Value {
    let works = |v: &&Value| {
        let used = v["authorizedGuestCount"].as_u64().unwrap_or(0);
        let most = v["authorizedGuestLimit"].as_u64();
        v["name"] == NAME
            && v["expired"] != true
            && most.is_none_or(|most| used < most)
            && !text(&v["code"]).is_empty()
    };
    let working = all.iter().filter(works);
    working.max_by_key(|v| time(&v["createdAt"])).map_or(
        Value::Null,
        |v| json!({"code":v["code"],"minutes":v["timeLimitMinutes"],"until":time(&v["expiresAt"])}),
    )
}

/// One point of the graph.
struct Part {
    at: i64,
    sum: [f64; 2],
    count: u32,
    /// The most that came in at once.
    most: f64,
}

/// What comes in and goes out.
#[derive(Default)]
pub struct Flow {
    parts: Vec<Part>,
    now: [f64; 2],
    since: Option<i64>,
    /// When the internet stopped answering.
    pub out: Option<i64>,
}

impl Flow {
    /// Takes what a gateway says about itself, and its speed where that is known better.
    pub fn add(&mut self, at: i64, v: &Value, speed: Option<[f64; 2]>) {
        // What a gateway receives on its uplink is what comes in.
        let rate = |key: &str| v["uplink"][key].as_f64().unwrap_or(0.) / 1e6;
        self.now = speed.unwrap_or_else(|| [rate("rxRateBps"), rate("txRateBps")]);
        self.since = stats("", v)["since"].as_i64();
        let [down, up] = self.now;
        let at = at / PART;
        match self.parts.last_mut() {
            Some(m) if m.at == at => {
                m.sum = [m.sum[0] + down, m.sum[1] + up];
                m.count += 1;
                m.most = m.most.max(down)
            }
            _ => self.parts.push(Part {
                at,
                sum: self.now,
                count: 1,
                most: down,
            }),
        }
        self.parts.retain(|m| m.at > at - TRAIL)
    }

    /// Whether so little comes in that the internet may be gone.
    pub fn quiet(&self) -> bool {
        self.now[0] < 0.02
    }

    pub fn shown(&self) -> Value {
        let point = |m: &Part| {
            let [down, up] = m.sum.map(|v| round(v / f64::from(m.count)));
            json!([m.at * PART, down, up])
        };
        let trail: Vec<_> = self.parts.iter().map(point).collect();
        let peak = self.parts.iter().map(|m| m.most).fold(0., f64::max);
        json!({"down":round(self.now[0]),"up":round(self.now[1]),"peak":round(peak),
            "since":self.since,"trail":trail,"out":self.out})
    }
}

/// What a doorbell or camera noticed.
#[derive(Debug, PartialEq)]
pub enum Event {
    Ring {
        id: String,
        camera: String,
        at: i64,
    },
    Saw {
        camera: String,
        what: &'static str,
        at: i64,
    },
}

pub fn event(v: &Value) -> Option<Event> {
    let item = &v["item"];
    let camera = item["device"].as_str()?.to_owned();
    let at = time(&item["start"]).unwrap_or_else(now);
    match text(&item["type"]) {
        "ring" => Some(Event::Ring {
            id: item["id"].as_str()?.into(),
            camera,
            at,
        }),
        "smartDetectZone" | "smartDetectLine" | "smartDetectLoiterZone" => {
            let known = [
                ("person", "person"),
                ("face", "person"),
                ("vehicle", "vehicle"),
                ("licensePlate", "vehicle"),
                ("package", "package"),
                ("animal", "animal"),
            ];
            let kinds = &item["smartDetectTypes"];
            let what = known.iter().find(|(name, _)| has(kinds, name))?.1;
            Some(Event::Saw { camera, what, at })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gateway_with_ports_is_a_gateway() {
        let v = json!({"id":"a","name":"","model":"UDM","state":"ONLINE",
            "features":["switching","accessPoint","gateway"]});
        let g = gear(&v);
        assert_eq!((text(&g["kind"]), text(&g["name"])), ("gateway", "UDM"));
        assert_eq!(g["ports"], true);
        let lost = json!({"id":"b","name":"Garden","state":"ISOLATED","features":["accessPoint"]});
        assert_eq!(gear(&lost)["state"], "offline");
    }

    #[test]
    fn a_gateway_is_found_without_its_feature() {
        let device = |model: &str, ip: &str| json!({"model":model,"ipAddress":ip,"features":[]});
        let switch = device("USW Flex 2.5G 5", "10.0.0.2");
        let find = |v: Value| gateway(&[switch.clone(), v], "https://10.0.0.1:443");
        for model in [
            "UDM Pro",
            "UCG Max",
            "UCG-Fiber",
            "UCGMAX",
            "Dream Router 7",
            "UX",
            "Cloud Gateway Max",
        ] {
            assert_eq!(find(device(model, "10.0.0.9")), Some(1), "{model}");
        }
        assert_eq!(find(device("New", "10.0.0.1")), Some(1));
        // The address that the provider gave to it.
        assert_eq!(find(device("New", "100.70.1.2")), Some(1));
        assert_eq!(find(device("U6 Mesh", "10.0.0.3")), None);
        assert_eq!(find(device("UXBDC8", "10.0.0.3")), None);
    }

    #[test]
    fn a_nameless_client_has_no_name() {
        let v = json!({"type":"WIRELESS","name":"AA:BB","macAddress":"aa:bb"});
        let c = client(&v).unwrap();
        assert_eq!((&c["name"], &c["wifi"]), (&json!(""), &json!(true)));
        assert!(client(&json!({"type":"VPN","name":"x"})).is_none());
    }

    #[test]
    fn an_empty_port_has_no_speed() {
        let v = json!({"interfaces":{"ports":[
            {"idx":1,"state":"DOWN","speedMbps":1000},
            {"idx":2,"state":"UP","speedMbps":2500,"poe":{"enabled":true,"state":"UP"}}]}});
        let all = ports(&v);
        assert_eq!(all[0]["speed"], Value::Null);
        assert_eq!(all[0]["poe"], false);
        assert_eq!(all[1]["speed"], 2500);
        assert_eq!(all[1]["power"], true);
    }

    #[test]
    fn the_newest_code_that_works() {
        let v = |code: &str, name: &str, day: u32, expired: bool, used: u64| {
            json!({"code":code,"name":name,"createdAt":format!("2026-12-{day}T10:00:00Z"),"expired":expired,
                "timeLimitMinutes":60,"authorizedGuestLimit":1,"authorizedGuestCount":used})
        };
        let all = [
            v("1", NAME, 20, false, 0),
            v("2", NAME, 21, false, 0),
            v("3", NAME, 22, true, 0),
            v("4", NAME, 23, false, 1),
            v("5", "Wedding", 24, false, 0),
        ];
        assert_eq!(code(&all)["code"], "2");
        assert_eq!(code(&[]), Value::Null);
    }

    #[test]
    fn the_graph_has_three_points_each_minute() {
        let mut flow = Flow::default();
        for (at, mbit) in [(0, 10), (5, 30), (40, 30), (45, 70), (3_630, 0)] {
            flow.add(
                at,
                &json!({"uplink":{"rxRateBps":mbit * 1_000_000,"txRateBps":0}}),
                None,
            )
        }
        let shown = flow.shown();
        // The first point is older than an hour by then.
        assert_eq!(shown["trail"], json!([[40, 50.0, 0.0], [3620, 0.0, 0.0]]));
        assert_eq!(shown["peak"], 70.0);
        assert!(flow.quiet());
    }

    #[test]
    fn events_that_nobody_shows_are_left_out() {
        let ring = json!({"type":"add","item":{"id":"r","type":"ring","device":"c","start":5_000}});
        let expected = Event::Ring {
            id: "r".into(),
            camera: "c".into(),
            at: 5,
        };
        assert_eq!(event(&ring), Some(expected));
        let saw = json!({"item":{"type":"smartDetectZone","device":"c","start":9_000,
            "smartDetectTypes":["licensePlate"]}});
        let what = event(&saw);
        assert!(matches!(
            what,
            Some(Event::Saw {
                what: "vehicle",
                ..
            })
        ));
        assert_eq!(event(&json!({"item":{"type":"motion","device":"c"}})), None);
        assert_eq!(event(&Value::Null), None);
    }

    #[test]
    fn a_sensor_only_tells_what_it_can_measure() {
        let v = json!({"id":"s","mountType":"door","state":"CONNECTED","isOpened":true,
            "openStatusChangedAt":7_000,"featureFlags":{"open":{}},
            "stats":{"temperature":{"value":0}},"batteryStatus":{"percentage":80}});
        let s = sensor(&v);
        assert_eq!(s["temperature"], Value::Null);
        assert_eq!(s["changed"], 7);
    }
}
