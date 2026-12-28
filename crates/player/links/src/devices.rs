//! Talks to OBS Studio on this computer and to smart lights at home. Passwords go to
//! the credential store of the system and are never sent back to the app.
use crate::house::{self, Rooms};
use margo_player_engine::{emit, follow_language, id, language, t, tries::Tries, vault::Vault};
use margo_player_trust::Trust;
use serde_json::{Value, json};
use std::{
    cell::Cell,
    io::{self, BufRead},
    net::{Ipv4Addr, TcpStream, ToSocketAddrs},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{Receiver, RecvTimeoutError, channel},
    },
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};

mod proof;
use proof::proof;

const STUDIO: Vault = Vault("Edge Deck - OBS");
const LIGHTS: Vault = Vault("Edge Deck - Lights");

pub fn run() {
    let (studio, to_studio) = channel();
    let (lamps, to_lamps) = channel();
    std::thread::spawn(move || obs(to_studio, Tries::default(), STUDIO));
    std::thread::spawn(move || lights(to_lamps, Tries::default(), Home::load, Home::save));
    let twitch = margo_player_twitch::start();
    let unifi = margo_player_unifi::start();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if let Ok(m) = serde_json::from_str::<Value>(&line) {
            follow_language(&m);
            let _ = match m["to"].as_str() {
                Some("obs") if m["op"] == "seen" => {
                    WATCHED.store(m["on"] == true, Relaxed);
                    continue;
                }
                Some("obs") => studio.send(m),
                Some("lights") => lamps.send(m),
                Some("twitch") => {
                    twitch.send(m);
                    continue;
                }
                Some("unifi") => {
                    unifi.send(m);
                    continue;
                }
                _ => continue,
            };
        }
    }
}

thread_local! {
    /// The attempt that the app is waiting for. OBS and the lights have a thread each.
    static TRY: Cell<u64> = const { Cell::new(0) };
}

/// What follows from an order that connects or lets go belongs to its attempt.
fn follow(m: &Value) {
    if let Some("connect" | "open" | "close" | "forget") = m["op"].as_str() {
        TRY.set(m["try"].as_u64().unwrap_or_default())
    }
}

fn tagged(mut v: Value) -> Value {
    v["try"] = json!(TRY.get());
    v
}

fn tell(v: Value) -> io::Result<()> {
    emit(tagged(v))
}

// OBS Studio

/// Whether somebody sees OBS. Its times are not asked for while nobody does.
static WATCHED: AtomicBool = AtomicBool::new(true);

fn ask(id: &str, kind: &str, data: Value) -> Value {
    json!({"op":6,"d":{"requestType":kind,"requestId":id,"requestData":data}})
}

/// What the app shows, and which microphone OBS uses.
#[derive(Default)]
struct Studio {
    password: String,
    shown: Value,
    mic: Option<String>,
    out: Vec<Value>,
    ready: bool,
    note: Option<String>,
}

impl Studio {
    fn new(password: String) -> Self {
        Self {
            password,
            shown: json!({"state":"ready","scenes":[],"scene":"","record":{},"stream":{},"mic":null}),
            ..Default::default()
        }
    }

    fn times(&mut self) {
        self.out.push(ask("record", "GetRecordStatus", json!({})));
        self.out.push(ask("stream", "GetStreamStatus", json!({})));
    }

    fn receive(&mut self, m: &Value) {
        let d = &m["d"];
        match m["op"].as_u64() {
            Some(0) => {
                // General, scenes, inputs and outputs.
                let mut hello = json!({"rpcVersion":1,"eventSubscriptions":1|4|8|64});
                let a = &d["authentication"];
                if let (Some(salt), Some(challenge)) = (a["salt"].as_str(), a["challenge"].as_str())
                {
                    hello["authentication"] = json!(proof(&self.password, salt, challenge));
                }
                self.out.push(json!({"op":1,"d":hello}));
            }
            Some(2) => {
                self.ready = true;
                self.out.push(ask("scenes", "GetSceneList", json!({})));
                self.out.push(ask("special", "GetSpecialInputs", json!({})));
                self.times()
            }
            Some(5) => {
                let e = &d["eventData"];
                match d["eventType"].as_str().unwrap_or_default() {
                    "CurrentProgramSceneChanged" => self.shown["scene"] = e["sceneName"].clone(),
                    "SceneListChanged" | "SceneNameChanged" | "CurrentSceneCollectionChanged" => {
                        self.out.push(ask("scenes", "GetSceneList", json!({})));
                        self.out.push(ask("special", "GetSpecialInputs", json!({})));
                    }
                    "InputMuteStateChanged" if e["inputName"].as_str() == self.mic.as_deref() => {
                        self.shown["mic"] = e["inputMuted"].clone()
                    }
                    "RecordStateChanged" | "StreamStateChanged" => self.times(),
                    _ => {}
                }
            }
            Some(7) => {
                let r = &d["responseData"];
                let id = d["requestId"].as_str().unwrap_or_default();
                if d["requestStatus"]["result"] != true {
                    if id == "order" {
                        self.note = Some(
                            d["requestStatus"]["comment"]
                                .as_str()
                                .unwrap_or(t!("player-obs-refused"))
                                .into(),
                        );
                    }
                    return;
                }
                match id {
                    "scenes" => {
                        self.shown["scene"] = r["currentProgramSceneName"].clone();
                        // OBS counts from the bottom of its list.
                        let all = r["scenes"].as_array().cloned().unwrap_or_default();
                        let names: Vec<_> =
                            all.iter().rev().map(|s| s["sceneName"].clone()).collect();
                        self.shown["scenes"] = json!(names)
                    }
                    "record" => {
                        self.shown["record"] = json!({"on":r["outputActive"],"paused":r["outputPaused"],"ms":r["outputDuration"]})
                    }
                    "stream" => {
                        self.shown["stream"] = json!({"on":r["outputActive"],"ms":r["outputDuration"],
                            "dropped":r["outputSkippedFrames"],"frames":r["outputTotalFrames"]})
                    }
                    "special" => {
                        self.mic = ["mic1", "mic2", "mic3", "mic4"]
                            .iter()
                            .find_map(|m| r[m].as_str())
                            .map(str::to_owned);
                        self.shown["mic"] = Value::Null;
                        if let Some(name) = &self.mic {
                            let one = json!({"inputName":name});
                            self.out.push(ask("mic", "GetInputMute", one));
                        }
                    }
                    "mic" => self.shown["mic"] = r["inputMuted"].clone(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn order(&mut self, m: &Value) {
        let (kind, data) = match m["op"].as_str().unwrap_or_default() {
            "record" => ("ToggleRecord", json!({})),
            "pause" => ("ToggleRecordPause", json!({})),
            "stream" => ("ToggleStream", json!({})),
            "scene" => ("SetCurrentProgramScene", json!({"sceneName":m["name"]})),
            "mic" => {
                if let Some(name) = &self.mic {
                    ("ToggleInputMute", json!({"inputName":name}))
                } else {
                    self.note = Some(t!("player-obs-no-microphone").into());
                    return;
                }
            }
            _ => return,
        };
        self.out.push(ask("order", kind, data))
    }
}

enum End {
    /// A new address or password.
    Again(Value),
    Lost,
    Password,
    Quit,
}

/// Where OBS listens. Nothing entered means that nobody wants a connection.
fn studio_address(text: &str) -> Option<String> {
    match text.trim() {
        "" => None,
        h if h.contains(':') => Some(h.to_owned()),
        h => Some(format!("{h}:4455")),
    }
}

fn studio(
    host: &str,
    password: String,
    given: bool,
    vault: &Vault,
    app: &Receiver<Value>,
    tries: &mut Tries,
) -> End {
    let wait = Duration::from_secs(2);
    let Some(stream) = host
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.find(std::net::SocketAddr::is_ipv4))
        .and_then(|a| TcpStream::connect_timeout(&a, wait).ok())
    else {
        return End::Lost;
    };
    let _ = stream.set_read_timeout(Some(wait));
    let _ = stream.set_write_timeout(Some(wait));
    let Ok((mut socket, _)) = tungstenite::client(format!("ws://{host}/"), stream) else {
        return End::Lost;
    };
    let mut studio = Studio::new(password);
    let mut told = Value::Null;
    let mut asked = Instant::now();
    let mut seen = None;
    loop {
        let watched = WATCHED.load(Relaxed);
        if seen != Some(watched) {
            seen = Some(watched);
            let often = Duration::from_millis(if watched { 40 } else { 400 });
            let _ = socket.get_mut().set_read_timeout(Some(often));
        }
        match read(&mut socket) {
            Ok(Some(m)) => studio.receive(&m),
            Ok(None) => {}
            Err(true) => return End::Password,
            Err(false) => return End::Lost,
        }
        loop {
            match app.try_recv() {
                Ok(m) if steers(&m) => return End::Again(m),
                // Only now is the new password the right one for the app too.
                Ok(m) if m["op"] == "keep" => {
                    if given {
                        let _ = if studio.password.is_empty() {
                            vault.clear()
                        } else {
                            vault.save(&studio.password)
                        };
                    }
                }
                Ok(m) if studio.ready => studio.order(&m),
                Ok(_) => {}
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(_) => return End::Quit,
            }
        }
        if studio.ready && watched && asked.elapsed() > Duration::from_secs(1) {
            asked = Instant::now();
            studio.times()
        }
        for m in std::mem::take(&mut studio.out) {
            if socket.send(Message::text(m.to_string())).is_err() {
                return End::Lost;
            }
        }
        if studio.ready {
            tries.reset();
            if let Some(note) = studio.note.take() {
                let _ = emit(json!({"obs_note":note}));
            }
            if told != studio.shown {
                told = studio.shown.clone();
                if tell(json!({"obs":told})).is_err() {
                    return End::Quit;
                }
            }
        }
    }
}

/// The next message, if there is one now. The error says whether the password was wrong.
fn read(socket: &mut WebSocket<TcpStream>) -> Result<Option<Value>, bool> {
    match socket.read() {
        Ok(Message::Text(t)) => Ok(serde_json::from_str(t.as_str()).ok()),
        Ok(Message::Close(why)) => Err(why.is_some_and(|c| u16::from(c.code) == 4009)),
        Ok(_) => Ok(None),
        Err(tungstenite::Error::Io(e))
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            Ok(None)
        }
        Err(_) => Err(false),
    }
}

/// Orders that end a connection, or the wait for the next one.
fn steers(m: &Value) -> bool {
    matches!(
        m["op"].as_str(),
        Some("connect" | "open" | "close" | "forget")
    )
}

/// Where to connect, and the password if a new one was entered.
type Wanted = Option<(String, Option<String>)>;

fn studio_wanted(m: &Value, old: Wanted) -> Wanted {
    let host = studio_address(m["host"].as_str().unwrap_or_default())?;
    // A password that could not be tried yet is still the newest one.
    let old = old.filter(|o| o.0 == host && m["saved"] != true);
    let given = m["password"].as_str().map(str::to_owned);
    let given = given.or_else(|| old?.1);
    Some((host, given))
}

fn obs(app: Receiver<Value>, mut tries: Tries, vault: Vault) {
    let mut wanted: Wanted = None;
    // Off after a wrong password, until the person asks again.
    let mut on = false;
    let mut next: Option<Value> = None;
    loop {
        let message = match next.take() {
            Some(m) => Some(m),
            None if !on => match app.recv() {
                Ok(m) => Some(m),
                Err(_) => return,
            },
            None => None,
        };
        if let Some(m) = message {
            follow(&m);
            match m["op"].as_str() {
                Some("connect") => {
                    wanted = studio_wanted(&m, wanted.take());
                    on = wanted.is_some();
                    tries.reset()
                }
                Some("forget") => {
                    wanted = None;
                    on = false;
                    let _ = vault.clear();
                }
                Some("close") => on = false,
                _ => {}
            }
            continue;
        }
        let Some((host, given)) = wanted.clone() else {
            on = false;
            continue;
        };
        let password = given
            .clone()
            .or_else(|| vault.load().ok().flatten())
            .unwrap_or_default();
        let (state, wait) = match studio(&host, password, given.is_some(), &vault, &app, &mut tries)
        {
            End::Quit => return,
            End::Again(m) => {
                next = Some(m);
                continue;
            }
            End::Lost => match tries.failed() {
                (wait, false) => ("closed", Some(wait)),
                (wait, true) => ("stopped", Some(wait)),
            },
            // A wrong password stays wrong until the user enters another one.
            End::Password => ("password", None),
        };
        let _ = tell(json!({"obs":{"state":state}}));
        let Some(wait) = wait else {
            on = false;
            continue;
        };
        match pause(&app, wait) {
            Ok(m) => next = m,
            Err(()) => return,
        }
    }
}

/// Wait, or stop waiting for a new connection.
fn pause(app: &Receiver<Value>, wait: Duration) -> Result<Option<Value>, ()> {
    let until = Instant::now() + wait;
    loop {
        match app.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(m) if steers(&m) => return Ok(Some(m)),
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => return Ok(None),
            Err(RecvTimeoutError::Disconnected) => return Err(()),
        }
    }
}

// Smart lights

const ROWS: usize = 60;
/// How often to look whether someone used a switch on the wall.
const LOOK: Duration = Duration::from_secs(4);
/// The same while nobody sees them. Buttons at the edge and rules still ask how they are.
const UNSEEN: Duration = Duration::from_secs(20);
/// How often to look whether something moved to another room.
const MOVED: Duration = Duration::from_mins(10);

#[derive(Clone, Debug, PartialEq)]
struct Home {
    /// Philips Hue, or else Home Assistant.
    hue: bool,
    base: String,
    token: String,
    /// The fingerprint of the certificate of a bridge.
    print: Option<String>,
}

fn at_home(host: &str) -> bool {
    host.parse::<Ipv4Addr>()
        .is_ok_and(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local())
}

/// The address of the system. A token never travels unprotected outside the home.
fn address(hue: bool, text: &str) -> Result<String, &'static str> {
    let text = text.trim().trim_end_matches('/');
    if hue {
        return if at_home(text) {
            Ok(format!("https://{text}"))
        } else {
            Err(id!("player-lights-address"))
        };
    }
    let (safe, rest) = match (text.strip_prefix("https://"), text.strip_prefix("http://")) {
        (Some(rest), _) => (true, rest),
        (_, Some(rest)) => (false, rest),
        _ => return Err(id!("player-lights-address-start")),
    };
    let name = rest.split([':', '/']).next().unwrap_or_default();
    if name.is_empty() || rest.contains(['@', ' ', '?', '#']) {
        return Err(id!("player-lights-address-check"));
    }
    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "a name in the network, not a file"
    )]
    if safe || at_home(name) || name == "localhost" || name.ends_with(".local") {
        Ok(text.into())
    } else {
        Err(id!("player-lights-address-secure"))
    }
}

/// Bridges sign their own certificate, so these are known by the one they showed before.
fn client(trust: Option<&Trust>) -> reqwest::blocking::Client {
    let mut http = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy();
    if let Some(config) = trust.and_then(Trust::config) {
        http = http.tls_backend_preconfigured(config)
    }
    http.build().unwrap_or_default()
}

/// Ask again when the connection breaks off, which programs that watch the network can
/// cause. Every order sets a fixed state, so a second one does no harm.
fn send(request: reqwest::blocking::RequestBuilder) -> Option<reqwest::blocking::Response> {
    for _ in 0..3 {
        match request.try_clone()?.send() {
            Ok(reply) => return Some(reply),
            Err(e) if e.is_timeout() => return None,
            Err(_) => std::thread::sleep(Duration::from_millis(60)),
        }
    }
    request.send().ok()
}

fn percent(level: &Value, most: f64) -> Value {
    level.as_f64().map_or(Value::Null, |v| {
        json!((v / most * 100.).round().clamp(1., 100.))
    })
}

impl Home {
    fn save(&self) {
        let v = json!({"hue":self.hue,"base":self.base,"token":self.token,"print":self.print});
        let _ = LIGHTS.save(&v.to_string());
    }

    /// An error means that the password store does not open.
    fn load() -> Result<Option<Self>, ()> {
        Ok(LIGHTS.load()?.and_then(|text| Self::read(&text)))
    }

    fn read(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            hue: v["hue"].as_bool()?,
            base: v["base"].as_str()?.into(),
            token: v["token"].as_str()?.into(),
            print: v["print"].as_str().map(str::to_owned),
        })
    }

    /// What tells whether the bridge is still the same one. One that was saved without a
    /// fingerprint is known from its next answer on.
    fn trust(&self) -> Option<Trust> {
        let known = || self.print.clone().map_or_else(Trust::default, Trust::only);
        self.hue.then(known)
    }

    /// What the app shows while there is no answer. It still says whose lights they are.
    fn missing(&self, state: &str, why: &'static str) -> Value {
        json!({
            "state":state, "hue":self.hue, "address":self.base,
            "note":language::text(why), "why":why,
        })
    }

    fn get(&self, http: &reqwest::blocking::Client, path: &str) -> Result<Value, &'static str> {
        let request = if self.hue {
            http.get(format!("{}/api/{}/{path}", self.base, self.token))
        } else {
            http.get(format!("{}/api/{path}", self.base))
                .bearer_auth(&self.token)
        };
        let reply = send(request).ok_or(id!("player-lights-unreachable"))?;
        if matches!(reply.status().as_u16(), 401 | 403) {
            return Err("denied");
        }
        let v: Value = reply.json().map_err(|_| id!("player-lights-unreadable"))?;
        // The bridge reports a removed app inside a normal answer.
        if v[0]["error"]["type"] == 1 {
            return Err("denied");
        }
        Ok(v)
    }

    fn rows(&self, http: &reqwest::blocking::Client) -> Result<Vec<Value>, &'static str> {
        Ok(self.look(http, None)?.0)
    }

    /// The lights, and the rest of the house where somebody wants to see it.
    fn look(
        &self,
        http: &reqwest::blocking::Client,
        rooms: Option<&Rooms>,
    ) -> Result<(Vec<Value>, Option<Value>), &'static str> {
        let mut rest = None;
        let mut rows = if self.hue {
            let mut rows = Vec::new();
            for (path, mark) in [("groups", "g"), ("lights", "l")] {
                let all = self.get(http, path)?;
                for (id, v) in all.as_object().into_iter().flatten() {
                    let room = mark == "g";
                    if room && !matches!(v["type"].as_str(), Some("Room" | "Zone")) {
                        continue;
                    }
                    let on = if room {
                        &v["state"]["any_on"]
                    } else {
                        &v["state"]["on"]
                    };
                    let bright = &v[if room { "action" } else { "state" }]["bri"];
                    rows.push(
                        json!({"id":format!("{mark}{id}"),"name":v["name"],"room":room,
                        "on":on == true,"level":percent(bright,254.)}),
                    );
                }
            }
            rows
        } else {
            let all = self.get(http, "states")?;
            rest = rooms.map(|rooms| house::read(&all, rooms));
            all.as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| {
                    let id = v["entity_id"].as_str()?;
                    let light = id.starts_with("light.");
                    if !light && !id.starts_with("switch.") || v["state"] == "unavailable" {
                        return None;
                    }
                    let a = &v["attributes"];
                    let on = v["state"] == "on";
                    // Lamps that only switch on and off have no brightness.
                    let modes = a["supported_color_modes"].as_array();
                    let dims = light && modes.is_none_or(|m| m.iter().any(|m| m != "onoff"));
                    let level = match percent(&a["brightness"], 255.) {
                        Value::Null if dims => json!(100),
                        _ if !dims => Value::Null,
                        v => v,
                    };
                    let rooms = a["entity_id"].is_array() || a["is_hue_group"] == true;
                    Some(
                        json!({"id":id,"name":a["friendly_name"].as_str().unwrap_or(id),
                        "room":rooms,"on":on,"level":level,"plug":!light}),
                    )
                })
                .collect()
        };
        rows.sort_by_key(|r| {
            (
                r["plug"] == true,
                r["room"] != true,
                r["name"].as_str().unwrap_or_default().to_lowercase(),
            )
        });
        rows.truncate(ROWS);
        Ok((rows, rest))
    }

    /// None when there was no answer. Without the right to ask there are no rooms.
    fn rooms(&self, http: &reqwest::blocking::Client) -> Option<Rooms> {
        let request = http
            .post(format!("{}/api/template", self.base))
            .bearer_auth(&self.token)
            .json(&json!({"template":house::ROOMS}));
        let reply = send(request)?;
        Some(Rooms::read(&reply.json().unwrap_or_default()))
    }

    /// Does something with a thing in the house.
    fn act(&self, http: &reqwest::blocking::Client, m: &Value) -> bool {
        let text = |key: &str| m[key].as_str().unwrap_or_default();
        let call = house::call(text("id"), text("act"), m["value"].as_f64());
        let Some((path, body)) = call.filter(|_| !self.hue) else {
            return false;
        };
        let request = http
            .post(format!("{}/api/services/{path}", self.base))
            .bearer_auth(&self.token)
            .json(&body);
        send(request).is_some_and(|r| r.status().is_success())
    }

    fn set(
        &self,
        http: &reqwest::blocking::Client,
        id: &str,
        on: bool,
        level: Option<u64>,
    ) -> bool {
        let level = level.map(|l| l.clamp(1, 100));
        let good = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.".contains(&b))
        };
        let request = if self.hue {
            let mut change = json!({"on":on});
            if let (true, Some(l)) = (on, level) {
                change["bri"] = json!((l * 254 / 100).max(1))
            }
            let path = match (id, id.split_at_checked(1)) {
                ("all", _) => "groups/0/action".into(),
                (_, Some(("g", n))) if good(n) => format!("groups/{n}/action"),
                (_, Some(("l", n))) if good(n) => format!("lights/{n}/state"),
                _ => return false,
            };
            http.put(format!("{}/api/{}/{path}", self.base, self.token))
                .json(&change)
        } else {
            if !good(id) {
                return false;
            }
            let mut change = json!({"entity_id":id});
            let light = id == "all" || id.starts_with("light.");
            if let (true, true, Some(l)) = (on, light, level) {
                change["brightness_pct"] = json!(l)
            }
            let kind = if light { "light" } else { "switch" };
            let act = if on { "turn_on" } else { "turn_off" };
            http.post(format!("{}/api/services/{kind}/{act}", self.base))
                .bearer_auth(&self.token)
                .json(&change)
        };
        send(request).is_some_and(|r| {
            r.status().is_success()
                && (!self.hue || r.json::<Value>().is_ok_and(|v| v[0].get("error").is_none()))
        })
    }
}

/// The app gets the text to show, and its name to know what went wrong.
fn said(state: &str, why: &'static str) -> Value {
    json!({"lights":{"state":state,"note":language::text(why),"why":why}})
}

fn say(state: &str, why: &'static str) {
    let _ = tell(said(state, why));
}

/// Find a bridge through the address service that Philips runs for this.
fn discover() -> Option<String> {
    let found: Value = client(None)
        .get("https://discovery.meethue.com/")
        .send()
        .ok()?
        .json()
        .ok()?;
    let ip = found[0]["internalipaddress"].as_str()?;
    at_home(ip).then(|| ip.to_owned())
}

/// A bridge lets a new app in after its button was pressed.
fn pair(base: &str, app: &Receiver<Value>) -> Result<Home, Option<Value>> {
    let trust = Trust::default();
    let http = client(Some(&trust));
    let until = Instant::now() + Duration::from_secs(60);
    say("press", id!("player-lights-press"));
    while Instant::now() < until {
        let reply = http
            .post(format!("{base}/api"))
            .json(&json!({"devicetype":"margo#display"}))
            .send()
            .and_then(reqwest::blocking::Response::json::<Value>);
        if let Ok(v) = reply {
            if let Some(token) = v[0]["success"]["username"].as_str() {
                return Ok(Home {
                    hue: true,
                    base: base.into(),
                    token: token.into(),
                    print: trust.print(),
                });
            }
        } else {
            say("setup", id!("player-lights-bridge-unreachable"));
            return Err(None);
        }
        match pause(app, Duration::from_secs(2)) {
            Ok(None) => {}
            Ok(m) => return Err(m),
            Err(()) => return Err(Some(json!({"op":"quit"}))),
        }
    }
    say("setup", id!("player-lights-too-late"));
    Err(None)
}

fn lights(
    app: Receiver<Value>,
    mut tries: Tries,
    load: impl Fn() -> Result<Option<Home>, ()>,
    save: impl Fn(&Home),
) {
    let mut wait = LOOK;
    let mut home: Option<Home> = None;
    let mut next: Option<Value> = None;
    let mut told = Value::Null;
    let mut trust = None;
    let mut http = client(None);
    let mut seen = true;
    // The rest of the house is only read while somebody sees it.
    let mut wide = false;
    let mut rooms: Option<(Rooms, Instant)> = None;
    let mut shown = Value::Null;
    loop {
        let message = match (next.take(), &home) {
            (Some(m), _) => Some(m),
            (None, None) => match app.recv() {
                Ok(m) => Some(m),
                Err(_) => return,
            },
            (None, Some(_)) => match app.recv_timeout(wait) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(_) => return,
            },
        };
        if let Some(m) = &message {
            follow(m);
            // Another home may follow, and the app forgets what it knew.
            if steers(m) {
                rooms = None;
                shown = Value::Null
            }
        }
        match message.as_ref().and_then(|m| m["op"].as_str()) {
            Some("quit") => return,
            Some("open") => match load() {
                Ok(Some(h)) => {
                    tries.reset();
                    trust = h.trust();
                    http = client(trust.as_ref());
                    home = Some(h);
                    told = Value::Null
                }
                Ok(None) => {
                    home = None;
                    say("setup", "");
                    continue;
                }
                Err(()) => {
                    home = None;
                    say("stopped", id!("player-lights-locked"));
                    continue;
                }
            },
            Some("close") => {
                home = None;
                continue;
            }
            // The app added the new ones, so they take the place of the old.
            Some("keep") => {
                if let Some(h) = &home {
                    save(h)
                }
                continue;
            }
            Some("forget") => {
                home = None;
                let _ = LIGHTS.clear();
                say("setup", "");
                continue;
            }
            Some("connect") => {
                let m = message.as_ref().unwrap();
                let hue = m["hue"] == true;
                let mut host = m["host"].as_str().unwrap_or_default().trim().to_owned();
                if hue && host.is_empty() {
                    say("search", id!("player-lights-looking"));
                    let Some(ip) = discover() else {
                        say("setup", id!("player-lights-no-bridge"));
                        continue;
                    };
                    host = ip
                }
                let token = m["token"].as_str().unwrap_or_default().trim().to_owned();
                // Changing the address does not ask for the token again.
                let old = (m["saved"] == true).then(&load).and_then(|h| h.ok()?);
                let token = old.filter(|h| !h.hue && !hue).map_or(token, |h| h.token);
                if !hue && token.is_empty() {
                    say("setup", id!("player-lights-enter-token"));
                    continue;
                }
                let base = match address(hue, &host) {
                    Ok(b) => b,
                    Err(why) => {
                        say("setup", why);
                        continue;
                    }
                };
                let new = if hue {
                    match pair(&base, &app) {
                        Ok(h) => h,
                        Err(m) => {
                            next = m;
                            continue;
                        }
                    }
                } else {
                    Home {
                        hue,
                        base,
                        token,
                        print: None,
                    }
                };
                trust = new.trust();
                http = client(trust.as_ref());
                match new.rows(&http) {
                    Ok(_) => {
                        home = Some(new);
                        told = Value::Null
                    }
                    Err("denied") => {
                        say("setup", id!("player-lights-token-refused"));
                        continue;
                    }
                    Err(why) => {
                        say("setup", why);
                        continue;
                    }
                }
            }
            Some("seen") => seen = message.as_ref().is_some_and(|m| m["on"] == true),
            Some("house") => {
                wide = message.as_ref().is_some_and(|m| m["on"] == true);
                shown = Value::Null
            }
            Some(op @ ("set" | "do")) => {
                let (Some(h), Some(m)) = (&home, &message) else {
                    continue;
                };
                if op == "do" {
                    shown = Value::Null;
                    if !h.act(&http, m) {
                        let _ = emit(json!({"house_failed":m["id"]}));
                    }
                } else {
                    let id = m["id"].as_str().unwrap_or_default();
                    if !h.set(&http, id, m["on"] == true, m["level"].as_u64()) {
                        let _ = emit(json!({"lights_note":t!("player-lights-unchanged")}));
                    }
                }
                // Lamps need a moment to report their new state.
                match app.recv_timeout(Duration::from_millis(350)) {
                    Ok(m) => {
                        next = Some(m);
                        continue;
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(_) => return,
                }
                told = Value::Null
            }
            _ => {}
        }
        let Some(h) = &mut home else { continue };
        if wide
            && !h.hue
            && rooms.as_ref().is_none_or(|r| r.1.elapsed() > MOVED)
            && let Some(found) = h.rooms(&http)
        {
            rooms = Some((found, Instant::now()))
        }
        let none = Rooms::default();
        let known = rooms.as_ref().map_or(&none, |r| &r.0);
        let now = match h.look(&http, wide.then_some(known)) {
            Ok((rows, rest)) => {
                if let Some(rest) = rest.filter(|rest| *rest != shown) {
                    shown = rest;
                    if tell(json!({"house":shown})).is_err() {
                        return;
                    }
                }
                tries.reset();
                wait = if seen { LOOK } else { UNSEEN };
                if h.print.is_none()
                    && let Some(print) = trust.as_ref().and_then(Trust::print)
                {
                    h.print = Some(print);
                    save(h)
                }
                json!({"state":"ready","hue":h.hue,"address":h.base,"rows":rows})
            }
            Err("denied") => {
                let _ = tell(json!({"lights":h.missing("setup", id!("player-lights-removed"))}));
                home = None;
                continue;
            }
            Err(_) if trust.as_ref().is_some_and(Trust::broken) => {
                let _ = tell(json!({"lights":h.missing("setup", id!("player-lights-changed"))}));
                home = None;
                continue;
            }
            Err(why) => {
                let (later, away) = tries.failed();
                wait = later;
                h.missing(if away { "stopped" } else { "lost" }, why)
            }
        };
        if now != told {
            told = now;
            if tell(json!({"lights":told})).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests;
