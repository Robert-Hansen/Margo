//! What is read again and again, and only while a widget needs it.
use super::*;
use api::{is_id, now, time};
use margo_player_engine::sized;
use shape::{Event, event, text};
use std::net::{TcpStream, ToSocketAddrs};

/// The size of the pictures of cameras, in pixels.
const PICTURE: [u32; 2] = [640, 360];
/// Consoles take about ten questions a second.
const STILLS: usize = 4;

pub const FLOW: Duration = Duration::from_secs(5);
const STILL: Duration = Duration::from_secs(3);
const OFTEN: Duration = Duration::from_secs(10);
const CLIENTS: Duration = Duration::from_secs(15);
const SELDOM: Duration = Duration::from_mins(1);

/// Whether the internet answers. This asks the maker of the console, which the console itself
/// talks to all the time.
pub fn reach() -> bool {
    let Ok(mut all) = ("www.ui.com", 443).to_socket_addrs() else {
        return false;
    };
    all.any(|a| TcpStream::connect_timeout(&a, Duration::from_secs(4)).is_ok())
}

impl Worker {
    /// Everything that is shown is read now.
    pub(crate) fn look(&mut self) {
        if self.wants.events && self.parts[1] {
            if self.line.is_none() {
                self.after("line", Duration::ZERO)
            }
        } else {
            self.due.remove("line");
            self.line = None
        }
        for (what, wanted) in self.needs() {
            if wanted {
                self.after(what, Duration::ZERO)
            } else {
                self.due.remove(what);
            }
        }
    }

    fn needs(&self) -> [(&'static str, bool); 12] {
        let w = &self.wants;
        let [network, protect] = self.parts;
        [
            // Somebody just opened it and looks at it.
            ("one", network && w.one.is_some()),
            // Also tells which device is the gateway.
            (
                "gear",
                network && (w.gear || w.flow || w.traffic || w.one.is_some()),
            ),
            ("flow", network && w.flow),
            ("clients", network && w.clients),
            ("traffic", network && w.traffic),
            ("uplinks", network && !w.ports.is_empty()),
            ("blocked", network && w.blocked),
            ("ports", network && (w.gear || !w.ports.is_empty())),
            ("wifi", network && w.wifi.is_some()),
            ("cameras", protect && w.cameras),
            ("stills", protect && !w.stills.is_empty()),
            ("sensors", protect && w.sensors),
        ]
    }

    pub(crate) fn read(&mut self) -> Result<(), Why> {
        let Some(api) = self.api.clone() else {
            return Ok(());
        };
        for (what, wanted) in self.needs() {
            if !wanted || !self.is_due(what) {
                continue;
            }
            let (done, wait) = match what {
                "gear" => (self.read_gear(&api), OFTEN),
                "flow" => (self.read_flow(&api), self.ways.flow),
                "clients" => (self.read_clients(&api), CLIENTS),
                "traffic" => (self.read_traffic(&api), CLIENTS),
                "uplinks" => (self.read_uplinks(&api), SELDOM),
                "blocked" => (self.read_blocked(&api), SELDOM),
                "ports" if self.wants.ports.is_empty() => (self.read_ports(&api), SELDOM),
                "ports" => (self.read_ports(&api), OFTEN),
                "one" => (self.read_one(&api), OFTEN),
                "wifi" => (self.read_wifi(&api), SELDOM),
                "cameras" => (self.read_cameras(&api), OFTEN),
                "stills" => (self.read_stills(&api), STILL),
                _ => (self.read_sensors(&api), OFTEN),
            };
            match done {
                Ok(()) => {
                    self.lacks(what, false);
                    self.after(what, wait)
                }
                // It may be there after an update of the console.
                Err(Why::Not) => {
                    self.lacks(what, true);
                    self.after(what, SELDOM)
                }
                Err(why) => return Err(why),
            }
        }
        if self.is_due("line") {
            self.opened += 1;
            self.line = socket::open(&api, self.opened, self.news.clone());
            if self.line.is_none() {
                self.after("line", OFTEN)
            }
        }
        Ok(())
    }

    /// Tells the app what it need not wait for.
    fn lacks(&mut self, what: &'static str, yes: bool) {
        if yes {
            self.none.insert(what);
        } else {
            self.none.remove(what);
        }
        if yes || self.told.contains_key("none") {
            self.show("none", json!(self.none))
        }
    }

    fn read_gear(&mut self, api: &Api) -> Result<(), Why> {
        let devices = api.all("/devices")?;
        let mut all: Vec<_> = devices.iter().map(shape::gear).collect();
        let mac = |(i, v): (usize, &Value)| Some((v["macAddress"].as_str()?.to_lowercase(), i));
        self.macs = devices.iter().enumerate().filter_map(mac).collect();
        // Not every console says which one is the gateway.
        if !all.iter().any(|g| g["kind"] == "gateway")
            && let Some(i) = shape::gateway(&devices, &api.base)
        {
            all[i]["kind"] = json!("gateway")
        }
        for g in &mut all {
            // Only then it matters when it was last heard of.
            if g["state"] == "offline" {
                let id = text(&g["id"]);
                let last = api.site(&format!("/devices/{id}/statistics/latest"));
                let last = last.ok().and_then(|v| time(&v["lastHeartbeatAt"]));
                g["seen"] = json!(last)
            }
        }
        self.gear.clone_from(&all);
        self.show("gear", json!(all));
        Ok(())
    }

    fn read_flow(&mut self, api: &Api) -> Result<(), Why> {
        let gateway = self.gear.iter().find(|g| g["kind"] == "gateway");
        let Some(id) = gateway.map(|g| text(&g["id"]).to_owned()) else {
            self.show("flow", Value::Null);
            return Err(Why::Not);
        };
        let v = api.site(&format!("/devices/{id}/statistics/latest"))?;
        let speed = self.counted(api);
        self.flow.add(now(), &v, speed);
        if !self.flow.quiet() {
            self.missed = None;
            self.flow.out = None
        } else if !self.asking {
            // Looking up a name can take long without internet, so somebody else waits for it.
            let (reach, news) = (self.ways.reach, self.news.clone());
            self.asking = std::thread::Builder::new()
                .name("unifi-reach".into())
                .spawn(move || {
                    let _ = news.send(News::Reached(reach()));
                })
                .is_ok()
        }
        self.show("flow", self.flow.shown());
        Ok(())
    }

    /// The speed of the internet from what the gateway counted, where the console tells it.
    fn counted(&mut self, api: &Api) -> Option<[f64; 2]> {
        let gateway = self.gear.iter().position(|g| g["kind"] == "gateway")?;
        let mac = self.macs.iter().find(|(_, i)| **i == gateway)?.0.clone();
        let one = api.inside(&format!("/stat/device/{mac}")).ok()?;
        let up = &one.first()?["uplink"];
        let sums = [up["rx_bytes"].as_f64()?, up["tx_bytes"].as_f64()?];
        let at = one[0]["last_seen"].as_i64()?;
        self.meters.entry(mac).or_default().read(at, sums)
    }

    /// One missed answer says little, two in a row say that the internet is gone.
    pub(crate) fn reached(&mut self, yes: bool) {
        self.asking = false;
        if !self.ready {
            return;
        }
        if yes || !self.flow.quiet() {
            self.missed = None;
            self.flow.out = None
        } else if self.missed.is_some() {
            self.flow.out = self.missed
        } else {
            self.missed = Some(now())
        }
        self.show("flow", self.flow.shown())
    }

    fn read_clients(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.all("/clients")?;
        let mut all: Vec<_> = all.iter().filter_map(shape::client).collect();
        all.sort_by_key(|c| (text(&c["name"]).to_lowercase(), text(&c["mac"]).to_owned()));
        self.show("clients", json!(all));
        Ok(())
    }

    /// One of the devices of UniFi, by its hardware address.
    fn known(&self, mac: &Value) -> Option<&Value> {
        self.gear.get(*self.macs.get(&text(mac).to_lowercase())?)
    }

    fn read_traffic(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.inside("/stat/sta")?;
        let own = api.own().map(|ip| ip.to_string());
        let heard = all.iter().filter_map(|v| v["last_seen"].as_i64());
        // Compared with each other, as its clock may differ from the one here.
        let newest = heard.max().unwrap_or(0);
        let mut talks: Vec<_> = all
            .iter()
            .filter_map(|v| {
                let mut t = shape::talk(v, newest)?;
                if let Some((at, sums)) = shape::counts(v)
                    && let Some(speed) = self
                        .meters
                        .entry(text(&t["mac"]).into())
                        .or_default()
                        .read(at, sums)
                {
                    [t["down"], t["up"]] = speed.map(|v| json!(shape::round(v)))
                }
                let place = ["sw_mac", "ap_mac"][usize::from(v["is_wired"] != true)];
                t["at"] = self
                    .known(&v[place])
                    .map_or(Value::Null, |g| g["id"].clone());
                t["me"] = json!(own.as_deref().is_some_and(|ip| v["ip"] == ip));
                Some(t)
            })
            .collect();
        talks.sort_by(|a, b| text(&a["mac"]).cmp(text(&b["mac"])));
        let me = talks.iter().find(|t| t["me"] == true);
        self.me = me.map(|t| text(&t["mac"]).to_owned());
        self.show("traffic", json!(talks));
        Ok(())
    }

    /// Which device of UniFi hangs on which port of another one.
    fn read_uplinks(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.inside("/stat/device")?;
        let link = |v: &Value| {
            let up = &v["uplink"];
            let (on, me) = (self.known(&up["uplink_mac"])?, self.known(&v["mac"])?);
            let port = up["uplink_remote_port"].as_u64()?;
            Some(json!({"at":on["id"],"port":port,"name":me["name"]}))
        };
        let links: Vec<_> = all.iter().filter_map(link).collect();
        self.show("uplinks", json!(links));
        Ok(())
    }

    fn read_blocked(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.inside("/rest/user")?;
        let all: Vec<_> = all.iter().filter_map(shape::blocked).collect();
        // The app may show already what it asked for, so it needs every answer.
        self.told.remove("blocked");
        self.show("blocked", json!(all));
        Ok(())
    }

    fn read_ports(&mut self, api: &Api) -> Result<(), Why> {
        let switches = self.gear.iter().filter(|g| g["ports"] == true);
        let mut ids: Vec<_> = switches.map(|g| text(&g["id"]).to_owned()).collect();
        if !self.wants.gear {
            ids.retain(|id| self.wants.ports.contains(id))
        }
        let mut all = json!({});
        for id in ids {
            match api.site(&format!("/devices/{id}")) {
                Ok(v) => all[id] = json!(shape::ports(&v)),
                // It just went away.
                Err(Why::Not) => {}
                Err(why) => return Err(why),
            }
        }
        self.show("ports", all);
        Ok(())
    }

    fn read_one(&mut self, api: &Api) -> Result<(), Why> {
        let id = self.wants.one.clone().unwrap_or_default();
        if !is_id(&id) {
            return Err(Why::Not);
        }
        let v = api.site(&format!("/devices/{id}/statistics/latest"))?;
        self.show("one", shape::stats(&id, &v));
        Ok(())
    }

    /// The app only gets the password of the WiFi that it shows.
    pub(crate) fn read_wifi(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.all("/wifi/broadcasts")?;
        let on = || all.iter().filter(|v| v["enabled"] == true);
        let names: Vec<_> = on().map(|v| text(&v["name"])).collect();
        let chosen = self.wants.wifi.clone().unwrap_or_default();
        let one = on().find(|v| {
            let name = text(&v["name"]);
            if chosen.is_empty() {
                shape::for_guests(name)
            } else {
                name == chosen
            }
        });
        let mut wifi = json!({"names":names});
        if let Some(v) = one {
            let whole = api.site(&format!("/wifi/broadcasts/{}", text(&v["id"])))?;
            let safe = &whole["securityConfiguration"];
            wifi["name"] = v["name"].clone();
            wifi["secret"] = safe["passphrase"].clone();
            // Those for companies ask for a name too, which a picture cannot hold.
            wifi["open"] = json!(safe["type"] == "OPEN");
            wifi["hidden"] = json!(whole["hideName"] == true);
            // Only a WiFi with a page for guests asks for a code.
            wifi["portal"] = json!(v["hotspotConfiguration"]["type"] == "CAPTIVE_PORTAL")
        }
        let codes = if wifi["portal"] == true {
            api.all("/hotspot/vouchers")?
        } else {
            Vec::new()
        };
        self.show("wifi", wifi);
        self.show("code", shape::code(&codes));
        Ok(())
    }

    pub(crate) fn read_cameras(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.protect("/cameras")?;
        let lights = api.protect("/lights").unwrap_or_default();
        let lights = lights.as_array().cloned().unwrap_or_default();
        let all = all.as_array().into_iter().flatten();
        let all: Vec<_> = all.map(|v| shape::camera(v, &lights)).collect();
        self.show("cameras", json!(all));
        Ok(())
    }

    fn picture(api: &Api, camera: &str) -> Result<Value, Why> {
        let [w, h] = PICTURE;
        let bytes = api.snapshot(camera)?;
        let cover = sized(&bytes, w, h).ok_or(Why::Not)?;
        Ok(json!({"id":camera,"w":w,"h":h,"cover":cover}))
    }

    fn read_stills(&mut self, api: &Api) -> Result<(), Why> {
        let wanted = self.wants.stills.clone();
        let (wanted, rest) = wanted.split_at(wanted.len().min(STILLS));
        let mut blind = rest.to_vec();
        for id in wanted.iter().filter(|id| is_id(id)) {
            match Self::picture(api, id) {
                Ok(v) => self.say("still", v),
                // A camera without power has no picture. The others still do.
                Err(Why::Not) => blind.push(id.clone()),
                Err(why) => return Err(why),
            }
        }
        if !blind.is_empty() || self.told.contains_key("blind") {
            self.show("blind", json!(blind))
        }
        Ok(())
    }

    fn read_sensors(&mut self, api: &Api) -> Result<(), Why> {
        let all = api.protect("/sensors")?;
        let all: Vec<_> = all
            .as_array()
            .into_iter()
            .flatten()
            .map(shape::sensor)
            .collect();
        self.show("sensors", json!(all));
        Ok(())
    }

    pub(crate) fn hear(&mut self, number: u64, heard: Heard) {
        if self.line.as_ref().is_none_or(|l| l.number != number) {
            return;
        }
        let v = match heard {
            Heard::Message(v) => v,
            Heard::Lost => {
                self.line = None;
                return self.after("line", OFTEN);
            }
        };
        match event(&v) {
            Some(Event::Ring { id, camera, at }) => {
                self.say("ring", json!({"id":id,"camera":camera,"at":at}));
                // Who rings may leave again soon, so the picture is taken at once.
                if let Some(api) = self.api.clone().filter(|_| is_id(&camera))
                    && let Ok(mut v) = Self::picture(&api, &camera)
                {
                    v["id"] = json!(id);
                    self.say("face", v)
                }
            }
            Some(Event::Saw { camera, what, at }) => {
                self.say("saw", json!({"camera":camera,"what":what,"at":at}))
            }
            None => {}
        }
    }
}
