//! Voice calls in the Discord app on this computer. Discord offers a local connection
//! that lets an approved application see the current call and change voice settings.
//! The account itself stays in Discord: this never signs in as the user.
use crate::pipe::{CLOSE, FRAME, HELLO, PING, PONG, packet, places};
use margo_player_engine::{follow_language, pixels, t, tries::Tries, vault::Vault};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

const VAULT: Vault = Vault("Edge Deck - Discord");
const SCOPES: [&str; 3] = ["rpc", "rpc.voice.read", "rpc.voice.write"];
/// Asked for only when the user turns on message pop-ups.
const MESSAGES: &str = "rpc.notifications.read";
const PICTURES: &str = "https://cdn.discordapp.com/";
const CALL_EVENTS: [&str; 5] = [
    "VOICE_STATE_CREATE",
    "VOICE_STATE_UPDATE",
    "VOICE_STATE_DELETE",
    "SPEAKING_START",
    "SPEAKING_STOP",
];
/// Renew the permission when it has less than this left, in seconds.
const RENEW: u64 = 3 * 86400;
const AVATAR: u32 = 128;

fn number(v: &Value) -> Option<&str> {
    v.as_str()
        .filter(|s| !s.is_empty() && s.len() < 24 && s.bytes().all(|c| c.is_ascii_digit()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Something to do after a message from Discord or the app.
#[derive(Debug, PartialEq)]
enum Out {
    Discord(Value),
    App(Value),
    /// The user agreed. Trade this code for a permission.
    Exchange(String),
    /// Discord did not accept the saved permission.
    Rejected,
    /// A picture to load: what the app calls it, and its address.
    Picture(String, String),
}

/// What is known about the current connection. It only reacts to messages, so it can
/// be tested without Discord.
#[derive(Default)]
struct Voice {
    app: String,
    allowed: bool,
    /// Whether the permission covers messages.
    messages: bool,
    channel: Option<String>,
    servers: HashMap<String, String>,
    /// A fresh look at the call is on its way, and whether another one is needed after it.
    looking: Option<bool>,
    serial: u64,
    /// Pictures that were asked for already.
    seen: HashSet<String>,
    out: Vec<Out>,
}

impl Voice {
    fn tell(&mut self, v: Value) {
        self.out.push(Out::App(v))
    }

    fn ask(&mut self, cmd: &str, tag: &str, args: Value) {
        self.serial += 1;
        let nonce = format!("{tag}#{}", self.serial);
        self.out
            .push(Out::Discord(json!({"cmd":cmd,"nonce":nonce,"args":args})))
    }

    fn follow(&mut self, on: bool, event: &str, args: Value) {
        let cmd = if on { "SUBSCRIBE" } else { "UNSUBSCRIBE" };
        self.ask(cmd, "follow", args);
        if let Some(Out::Discord(v)) = self.out.last_mut() {
            v["evt"] = json!(event)
        }
    }

    fn look(&mut self) {
        if let Some(again) = &mut self.looking {
            *again = true
        } else {
            self.looking = Some(false);
            self.ask("GET_SELECTED_VOICE_CHANNEL", "call", json!({}))
        }
    }

    fn authorize(&mut self, challenge: &str, messages: bool) {
        self.tell(json!({"state":"asking"}));
        let mut scopes = SCOPES.to_vec();
        if messages {
            scopes.push(MESSAGES)
        }
        let args = json!({"client_id":self.app,"scopes":scopes,"code_challenge":challenge,"code_challenge_method":"S256"});
        self.ask("AUTHORIZE", "authorize", args)
    }

    /// Refusing more than before leaves the old permission in place.
    fn denied(&mut self, why: &str) {
        let state = if self.allowed { "ready" } else { "connect" };
        self.tell(json!({"state":state,"messages":self.messages,"note":why}))
    }

    fn authenticate(&mut self, token: &str) {
        self.ask(
            "AUTHENTICATE",
            "authenticate",
            json!({"access_token":token}),
        )
    }

    /// A request from the app.
    fn command(&mut self, m: &Value) {
        if !self.allowed {
            return;
        }
        let id = number(&m["id"]).map(str::to_owned);
        match (m["op"].as_str().unwrap_or_default(), id) {
            ("voice", _) => {
                let mut args = json!({});
                for key in ["mute", "deaf"] {
                    if let Some(on) = m[key].as_bool() {
                        args[key] = json!(on)
                    }
                }
                self.ask("SET_VOICE_SETTINGS", "set", args)
            }
            ("leave", _) => self.ask("SELECT_VOICE_CHANNEL", "leave", json!({"channel_id":null})),
            ("join", Some(id)) => {
                // Tapping another channel is the user's wish to move there.
                let force = self.channel.is_some();
                let args = json!({"channel_id":id,"timeout":10,"force":force});
                self.ask("SELECT_VOICE_CHANNEL", "join", args)
            }
            ("person", Some(id)) => {
                let mut args = json!({"user_id":id});
                if let Some(volume) = m["volume"].as_u64() {
                    args["volume"] = json!(volume.min(200))
                }
                if let Some(mute) = m["mute"].as_bool() {
                    args["mute"] = json!(mute)
                }
                self.ask("SET_USER_VOICE_SETTINGS", "person", args)
            }
            ("servers", _) => self.ask("GET_GUILDS", "servers", json!({})),
            ("channels", Some(id)) => {
                self.ask(
                    "GET_CHANNELS",
                    &format!("channels:{id}"),
                    json!({"guild_id":id}),
                );
            }
            _ => {}
        }
    }

    /// A message from Discord.
    fn message(&mut self, v: &Value) {
        let data = &v["data"];
        if v["cmd"] == "DISPATCH" {
            match v["evt"].as_str().unwrap_or_default() {
                "VOICE_SETTINGS_UPDATE" => self.settings(data),
                "SPEAKING_START" | "SPEAKING_STOP" => {
                    let on = v["evt"] == "SPEAKING_START";
                    self.tell(json!({"speaking":data["user_id"],"on":on}))
                }
                "VOICE_CHANNEL_SELECT"
                | "VOICE_STATE_CREATE"
                | "VOICE_STATE_UPDATE"
                | "VOICE_STATE_DELETE" => self.look(),
                "NOTIFICATION_CREATE" => {
                    let icon = data["icon_url"]
                        .as_str()
                        .filter(|u| u.starts_with(PICTURES) && u.len() < 300);
                    if let Some(url) = icon
                        && self.seen.insert(url.into())
                    {
                        self.out.push(Out::Picture(url.into(), url.into()))
                    }
                    let message = json!({"title":data["title"],"body":data["body"],"icon":icon});
                    self.tell(json!({"message":message}))
                }
                _ => {}
            }
            return;
        }
        let failed = v["evt"] == "ERROR";
        let tag = v["nonce"].as_str().unwrap_or_default();
        match tag.split('#').next().unwrap_or_default() {
            "authorize" => match data["code"].as_str().filter(|_| !failed) {
                Some(code) => self.out.push(Out::Exchange(code.into())),
                None => self.denied(t!("player-discord-no-permission")),
            },
            "authenticate" if failed => self.out.push(Out::Rejected),
            "authenticate" => {
                self.allowed = true;
                let me = &data["user"]["id"];
                self.tell(json!({"state":"ready","me":me,"messages":self.messages}));
                if self.messages {
                    self.follow(true, "NOTIFICATION_CREATE", json!({}))
                }
                self.ask("GET_GUILDS", "servers", json!({}));
                self.ask("GET_VOICE_SETTINGS", "settings", json!({}));
                self.follow(true, "VOICE_SETTINGS_UPDATE", json!({}));
                self.follow(true, "VOICE_CHANNEL_SELECT", json!({}));
                self.look()
            }
            "call" => {
                let again = self.looking.take() == Some(true);
                if !failed {
                    self.call(data)
                }
                if again {
                    self.look()
                }
            }
            "settings" if !failed => self.settings(data),
            "set" => {
                if failed {
                    self.tell(json!({"note":t!("player-discord-unchanged")}))
                }
                self.ask("GET_VOICE_SETTINGS", "settings", json!({}))
            }
            "person" if failed => {
                self.tell(json!({"note":t!("player-discord-unchanged")}));
                self.look()
            }
            "join" => {
                if failed {
                    self.tell(json!({"note":t!("player-discord-not-joined")}))
                }
                self.look()
            }
            "leave" => {
                if failed {
                    self.tell(json!({"note":t!("player-discord-not-left")}))
                }
                self.look()
            }
            "servers" if !failed => {
                let all = data["guilds"].as_array().cloned().unwrap_or_default();
                let all: Vec<_> = all
                    .iter()
                    .filter_map(|g| Some((number(&g["id"])?, g["name"].as_str()?)))
                    .collect();
                self.servers = all
                    .iter()
                    .map(|(id, name)| (id.to_string(), name.to_string()))
                    .collect();
                let all: Vec<_> = all
                    .iter()
                    .map(|(id, name)| json!({"id":id,"name":name}))
                    .collect();
                self.tell(json!({"servers":all}))
            }
            tag if tag.starts_with("channels:") => {
                // Voice channels are type 2 and stages type 13.
                let all: Vec<_> = data["channels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|c| c["type"] == 2 || c["type"] == 13)
                    .map(|c| json!({"id":c["id"],"name":c["name"]}))
                    .collect();
                self.tell(json!({"channels":all,"server":tag["channels:".len()..]}))
            }
            _ => {}
        }
    }

    fn settings(&mut self, data: &Value) {
        self.tell(json!({"mute":data["mute"]==true,"deaf":data["deaf"]==true}))
    }

    fn call(&mut self, data: &Value) {
        let channel = number(&data["id"]).map(str::to_owned);
        if channel != self.channel {
            let old = std::mem::replace(&mut self.channel, channel.clone());
            for (id, on) in [(old, false), (channel.clone(), true)] {
                if let Some(id) = id {
                    for event in CALL_EVENTS {
                        self.follow(on, event, json!({"channel_id":id}))
                    }
                }
            }
        }
        if channel.is_none() {
            self.tell(json!({"call":null}));
            return;
        }
        let mut people = Vec::new();
        for p in data["voice_states"].as_array().into_iter().flatten() {
            let (user, state) = (&p["user"], &p["voice_state"]);
            let Some(id) = number(&user["id"]) else {
                continue;
            };
            let hash = user["avatar"].as_str().filter(|h| {
                h.len() < 64 && h.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            });
            if let Some(hash) = hash
                && self.seen.insert(hash.into())
            {
                let url = format!("{PICTURES}avatars/{id}/{hash}.png?size={AVATAR}");
                self.out.push(Out::Picture(hash.into(), url))
            }
            let name = [&p["nick"], &user["global_name"], &user["username"]]
                .into_iter()
                .find_map(|n| n.as_str().filter(|n| !n.is_empty()))
                .unwrap_or(t!("player-discord-unknown"));
            let deaf = state["self_deaf"] == true || state["deaf"] == true;
            let mute = deaf
                || state["self_mute"] == true
                || state["mute"] == true
                || state["suppress"] == true;
            people.push(json!({"id":id,"name":name,"avatar":hash,"mute":mute,"deaf":deaf,"volume":p["volume"].as_f64().unwrap_or(100.),"quiet":p["mute"]==true}))
        }
        let server = number(&data["guild_id"]).and_then(|id| self.servers.get(id));
        let call = json!({"id":channel,"name":data["name"],"server":server,"people":people});
        self.tell(json!({"call":call}))
    }
}

/// The saved permission. It never leaves this program except to Discord.
#[derive(Clone)]
struct Permit {
    access: String,
    refresh: String,
    until: u64,
    messages: bool,
}

impl Permit {
    fn read(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            access: v["access"].as_str()?.into(),
            refresh: v["refresh"].as_str()?.into(),
            until: v["until"].as_u64()?,
            messages: v["messages"] == true,
        })
    }

    fn save(&self) {
        let text = json!({"access":self.access,"refresh":self.refresh,"until":self.until,"messages":self.messages});
        let _ = VAULT.save(&text.to_string());
    }
}

#[derive(Debug)]
enum Denied {
    /// Discord said no, so asking again needs the user.
    Refused,
    Offline,
}

fn request(form: &[(&str, &str)]) -> Result<Permit, Denied> {
    let reply = client()
        .ok_or(Denied::Offline)?
        .post("https://discord.com/api/v10/oauth2/token")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(encode(form))
        .send()
        .map_err(|_| Denied::Offline)?;
    // Too many requests is not a refusal.
    if reply.status().is_client_error() && reply.status() != 429 {
        return Err(Denied::Refused);
    }
    let v: Value = reply
        .error_for_status()
        .and_then(reqwest::blocking::Response::json)
        .map_err(|_| Denied::Offline)?;
    let text = |key: &str| v[key].as_str().map(str::to_owned).ok_or(Denied::Offline);
    Ok(Permit {
        access: text("access_token")?,
        refresh: text("refresh_token")?,
        until: now() + v["expires_in"].as_u64().unwrap_or(0),
        messages: v["scope"]
            .as_str()
            .is_some_and(|s| s.split(' ').any(|s| s == MESSAGES)),
    })
}

fn encode(form: &[(&str, &str)]) -> String {
    let mut url = reqwest::Url::parse("https://discord.com").unwrap();
    url.query_pairs_mut().extend_pairs(form);
    url.query().unwrap_or_default().into()
}

fn client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent("DiscordBot (https://discord.com, 1)")
        .timeout(Duration::from_secs(20))
        .build()
        .ok()
}

fn picture(url: &str) -> Option<String> {
    use std::io::Read;

    let mut bytes = Vec::new();
    let reply = client()?.get(url).send().ok()?.error_for_status().ok()?;
    reply.take(4_000_000).read_to_end(&mut bytes).ok()?;
    pixels(&bytes, AVATAR)
}

/// A secret for one permission request, and the fingerprint Discord sees first.
fn secret() -> Option<(String, String)> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};

    let mut bytes = [0u8; 48];
    getrandom::fill(&mut bytes).ok()?;
    let secret = URL_SAFE_NO_PAD.encode(bytes);
    let print = URL_SAFE_NO_PAD.encode(Sha256::digest(secret.as_bytes()));
    Some((secret, print))
}

trait Pipe: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Pipe for T {}

#[cfg(windows)]
async fn open() -> Option<Box<dyn Pipe>> {
    places().find_map(|path| {
        let pipe = tokio::net::windows::named_pipe::ClientOptions::new()
            .open(path)
            .ok()?;
        Some(Box::new(pipe) as Box<dyn Pipe>)
    })
}

#[cfg(unix)]
async fn open() -> Option<Box<dyn Pipe>> {
    for path in places() {
        if let Ok(socket) = tokio::net::UnixStream::connect(path).await {
            return Some(Box::new(socket));
        }
    }
    None
}

async fn send(pipe: &mut (impl AsyncWrite + Unpin), code: u32, body: &[u8]) -> std::io::Result<()> {
    pipe.write_all(&packet(code, body)).await?;
    pipe.flush().await
}

async fn receive(pipe: &mut (impl AsyncRead + Unpin)) -> std::io::Result<(u32, Vec<u8>)> {
    let kind = pipe.read_u32_le().await?;
    let size = pipe.read_u32_le().await? as usize;
    // The channel list of a big server is far larger than other messages.
    if size > 16 << 20 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; size];
    pipe.read_exact(&mut body).await?;
    Ok((kind, body))
}

enum Event {
    Frame(u32, Vec<u8>),
    Lost,
    Permit(Result<Permit, Denied>),
}

enum End {
    /// Margo closed.
    Quit,
    Lost,
    /// The permission was given up. Start over.
    Again,
}

pub fn run(app: &str) {
    let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    else {
        return;
    };
    let (tx, mut commands) = unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(m) = serde_json::from_str::<Value>(&line) {
                follow_language(&m);
                if tx.send(m).is_err() {
                    break;
                }
            }
        }
    });
    rt.block_on(keep(app, &mut commands, Tries::default(), open));
    rt.shutdown_background()
}

/// Stay connected. After too many failures it waits until the person asks again.
async fn keep(
    app: &str,
    commands: &mut UnboundedReceiver<Value>,
    mut tries: Tries,
    open: impl AsyncFn() -> Option<Box<dyn Pipe>>,
) {
    let mut seen = HashSet::new();
    let mut told = "";
    loop {
        if let Some(pipe) = open().await {
            told = "";
            let mut voice = Voice {
                app: app.into(),
                seen: std::mem::take(&mut seen),
                ..Default::default()
            };
            let end = talk(pipe, &mut voice, commands).await;
            seen = std::mem::take(&mut voice.seen);
            if voice.allowed {
                tries.reset()
            }
            match end {
                End::Quit => return,
                End::Again => continue,
                End::Lost => {}
            }
        }
        let wait = tries.failed();
        let state = if wait.is_some() { "closed" } else { "stopped" };
        if told != state {
            told = state;
            if margo_player_engine::emit(json!({"state":state})).is_err() {
                return;
            }
        }
        let pause = async {
            match wait {
                Some(wait) => tokio::time::sleep(wait).await,
                None => std::future::pending().await,
            }
        };
        tokio::pin!(pause);
        loop {
            tokio::select! {
                () = &mut pause => break,
                m = commands.recv() => match m {
                    None => return,
                    Some(m) if m["op"] == "connect" => {
                        tries.reset();
                        break;
                    }
                    // Discord can also be removed while it is closed.
                    Some(m) if m["op"] == "forget" => {
                        let _ = VAULT.clear();
                    }
                    Some(_) => {}
                },
            }
        }
    }
}

/// Work with one connection until it ends.
async fn talk(
    pipe: Box<dyn Pipe>,
    voice: &mut Voice,
    commands: &mut UnboundedReceiver<Value>,
) -> End {
    let (mut input, mut output) = tokio::io::split(pipe);
    let (tx, mut events) = unbounded_channel();
    let reader = tx.clone();
    let reading = tokio::spawn(async move {
        while let Ok((kind, body)) = receive(&mut input).await {
            if reader.send(Event::Frame(kind, body)).is_err() {
                return;
            }
        }
        let _ = reader.send(Event::Lost);
    });
    let end = session(&mut output, voice, commands, &tx, &mut events).await;
    reading.abort();
    end
}

async fn session(
    output: &mut (impl AsyncWrite + Unpin),
    voice: &mut Voice,
    commands: &mut UnboundedReceiver<Value>,
    tx: &UnboundedSender<Event>,
    events: &mut UnboundedReceiver<Event>,
) -> End {
    let hello = json!({"v":1,"client_id":voice.app}).to_string();
    if send(output, HELLO, hello.as_bytes()).await.is_err() {
        return End::Lost;
    }
    let mut permit: Option<Permit> = None;
    let mut proof = String::new();
    let mut renewed = false;
    let trade = |app: &str, form: Vec<(&'static str, String)>| {
        let (tx, app) = (tx.clone(), app.to_owned());
        tokio::task::spawn_blocking(move || {
            let mut all = vec![("client_id", app.as_str())];
            all.extend(form.iter().map(|(k, v)| (*k, v.as_str())));
            let _ = tx.send(Event::Permit(request(&all)));
        });
    };
    let renew = |app: &str, p: &Permit| {
        let refresh = p.refresh.clone();
        trade(
            app,
            vec![
                ("grant_type", "refresh_token".into()),
                ("refresh_token", refresh),
            ],
        )
    };
    loop {
        tokio::select! {
            m = commands.recv() => {
                let Some(m) = m else { return End::Quit };
                match m["op"].as_str().unwrap_or_default() {
                    // Turning messages on needs a wider permission the first time.
                    "messages" if voice.messages || m["on"] != true => {
                        if voice.allowed && voice.messages {
                            voice.follow(m["on"] == true, "NOTIFICATION_CREATE", json!({}))
                        }
                    }
                    "connect" | "messages" if !voice.allowed || m["op"] == "messages" => {
                        if let Some((secret, print)) = secret() {
                            proof = secret;
                            voice.authorize(&print, m["op"] == "messages" || m["messages"] == true)
                        }
                    }
                    "forget" => {
                        let _ = VAULT.clear();
                        return End::Again;
                    }
                    _ => voice.command(&m),
                }
            }
            event = events.recv() => match event {
                None | Some(Event::Lost) => return End::Lost,
                Some(Event::Frame(PING, body)) => {
                    if send(output, PONG, &body).await.is_err() {
                        return End::Lost;
                    }
                }
                Some(Event::Frame(CLOSE, _)) => return End::Lost,
                Some(Event::Frame(_, body)) => {
                    let Ok(v) = serde_json::from_slice::<Value>(&body) else { continue };
                    if v["evt"] == "READY" {
                        permit = VAULT.load().ok().flatten().and_then(|t| Permit::read(&t));
                        voice.messages = permit.as_ref().is_some_and(|p| p.messages);
                        match &permit {
                            None => voice.tell(json!({"state":"connect"})),
                            Some(p) if p.until < now() + RENEW => {
                                renewed = true;
                                renew(&voice.app, p)
                            }
                            Some(p) => voice.authenticate(&p.access),
                        }
                    } else {
                        voice.message(&v)
                    }
                }
                Some(Event::Permit(Ok(new))) => {
                    new.save();
                    if voice.allowed {
                        // A wider permission counts from the next connection on.
                        return End::Again;
                    }
                    voice.messages = new.messages;
                    voice.authenticate(&new.access);
                    permit = Some(new);
                }
                Some(Event::Permit(Err(_))) if voice.allowed => {
                    voice.denied(t!("player-discord-unreachable"))
                }
                Some(Event::Permit(Err(why))) => match (why, &permit) {
                    // The old one works until it ends, or Discord rejects it.
                    (_, Some(p)) if p.until > now() => {
                        voice.authenticate(&p.access)
                    }
                    (Denied::Offline, Some(_)) => return End::Lost,
                    (Denied::Refused, Some(_)) => {
                        let _ = VAULT.clear();
                        permit = None;
                        voice.tell(json!({"state":"connect"}))
                    }
                    (_, None) => voice.tell(
                        json!({"state":"connect","note":t!("player-discord-unreachable")}),
                    ),
                },
            }
        }
        for out in std::mem::take(&mut voice.out) {
            match out {
                Out::Discord(v) => {
                    if send(output, FRAME, v.to_string().as_bytes()).await.is_err() {
                        return End::Lost;
                    }
                }
                Out::App(v) => {
                    if margo_player_engine::emit(v).is_err() {
                        return End::Quit;
                    }
                }
                Out::Exchange(code) => {
                    permit = None;
                    renewed = true;
                    trade(
                        &voice.app,
                        vec![
                            ("grant_type", "authorization_code".into()),
                            ("code", code),
                            ("code_verifier", std::mem::take(&mut proof)),
                        ],
                    )
                }
                Out::Rejected => match &permit {
                    Some(p) if !renewed => {
                        renewed = true;
                        renew(&voice.app, p)
                    }
                    _ => {
                        let _ = VAULT.clear();
                        permit = None;
                        if margo_player_engine::emit(json!({"state":"connect"})).is_err() {
                            return End::Quit;
                        }
                    }
                },
                Out::Picture(name, url) => {
                    tokio::task::spawn_blocking(move || {
                        if let Some(data) = picture(&url) {
                            let _ = margo_player_engine::emit(json!({"avatar":name,"cover":data}));
                        }
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(voice: &mut Voice) -> Vec<Value> {
        let all = std::mem::take(&mut voice.out);
        all.into_iter()
            .filter_map(|o| match o {
                Out::Discord(v) => Some(v),
                _ => None,
            })
            .collect()
    }

    fn told(voice: &mut Voice) -> Vec<Value> {
        let all = std::mem::take(&mut voice.out);
        all.into_iter()
            .filter_map(|o| match o {
                Out::App(v) => Some(v),
                _ => None,
            })
            .collect()
    }

    fn reply(voice: &mut Voice, tag: &str, data: Value) {
        voice.message(&json!({"cmd":"X","nonce":format!("{tag}#9"),"data":data}))
    }

    fn joined() -> Voice {
        let mut v = Voice::default();
        reply(&mut v, "authenticate", json!({}));
        reply(
            &mut v,
            "servers",
            json!({"guilds":[{"id":"5","name":"Home"}]}),
        );
        v.out.clear();
        v
    }

    fn channel(id: &str) -> Value {
        json!({"id":id,"guild_id":"5","name":"Gaming","voice_states":[
            {"nick":"Al","volume":80,"mute":true,"user":{"id":"1","username":"alex","avatar":"abc"},"voice_state":{"self_mute":true}},
            {"nick":null,"user":{"id":"2","username":"sam","avatar":"../x"},"voice_state":{"self_deaf":true}}]})
    }

    #[test]
    fn a_call_lists_people_and_follows_its_channel() {
        let mut v = joined();
        reply(&mut v, "call", channel("10"));
        let url = "https://cdn.discordapp.com/avatars/1/abc.png?size=128";
        assert!(v.out.contains(&Out::Picture("abc".into(), url.into())));
        assert_eq!(
            told(&mut v),
            [
                json!({"call":{"id":"10","name":"Gaming","server":"Home","people":[
                {"id":"1","name":"Al","avatar":"abc","mute":true,"deaf":false,"volume":80.,"quiet":true},
                {"id":"2","name":"sam","avatar":null,"mute":true,"deaf":true,"volume":100.,"quiet":false}]}})
            ]
        );
        // The same channel is not followed twice, and pictures load once.
        reply(&mut v, "call", channel("10"));
        assert!(!v.out.iter().any(|o| matches!(o, Out::Picture(..))));
        assert!(sent(&mut v).is_empty());
        reply(&mut v, "call", channel("11"));
        let all = sent(&mut v);
        let count = |cmd: &str, id: &str| {
            all.iter()
                .filter(|m| m["cmd"] == cmd && m["args"]["channel_id"] == id)
                .count()
        };
        assert_eq!(
            (count("UNSUBSCRIBE", "10"), count("SUBSCRIBE", "11")),
            (5, 5)
        );
        reply(&mut v, "call", Value::Null);
        assert_eq!(told(&mut v), [json!({"call":null})]);
    }

    #[test]
    fn many_changes_ask_only_once_more() {
        let mut v = joined();
        v.looking = None;
        for _ in 0..5 {
            v.message(&json!({"cmd":"DISPATCH","evt":"VOICE_STATE_UPDATE","data":{}}));
        }
        assert_eq!(sent(&mut v).len(), 1);
        reply(&mut v, "call", Value::Null);
        assert_eq!(sent(&mut v).len(), 1);
        reply(&mut v, "call", Value::Null);
        assert!(sent(&mut v).is_empty());
    }

    #[test]
    fn commands_need_permission() {
        let mut v = Voice::default();
        v.command(&json!({"op":"voice","mute":true}));
        assert!(v.out.is_empty());
        let mut v = joined();
        v.command(&json!({"op":"voice","mute":true}));
        assert_eq!(sent(&mut v)[0]["args"], json!({"mute":true}));
        v.command(&json!({"op":"join","id":"10"}));
        assert_eq!(sent(&mut v)[0]["args"]["force"], false);
        v.channel = Some("10".into());
        v.command(&json!({"op":"join","id":"11"}));
        assert_eq!(sent(&mut v)[0]["args"]["force"], true);
        v.command(&json!({"op":"leave"}));
        assert_eq!(sent(&mut v)[0]["args"], json!({"channel_id":null}));
        v.command(&json!({"op":"join","id":"x"}));
        assert!(v.out.is_empty());
    }

    #[test]
    fn only_voice_channels_are_offered() {
        let mut v = joined();
        let all = json!({"channels":[{"id":"1","name":"chat","type":0},{"id":"2","name":"Talk","type":2},{"id":"3","name":"Stage","type":13}]});
        reply(&mut v, "channels:5", all);
        assert_eq!(
            told(&mut v),
            [json!({"server":"5","channels":[{"id":"2","name":"Talk"},{"id":"3","name":"Stage"}]})]
        );
    }

    #[test]
    fn a_refused_request_returns_to_the_connect_button() {
        let mut v = Voice::default();
        v.authorize("print", false);
        assert_eq!(told(&mut v)[0]["state"], "asking");
        v.message(&json!({"evt":"ERROR","nonce":"authorize#1","data":{"code":5000}}));
        assert_eq!(told(&mut v)[0]["state"], "connect");
        v.message(&json!({"evt":"ERROR","nonce":"authenticate#1","data":{"code":4009}}));
        assert_eq!(v.out, [Out::Rejected]);
    }

    #[test]
    fn messages_need_their_own_permission() {
        let mut v = joined();
        v.authorize("print", true);
        let all = sent(&mut v);
        let scopes = all[0]["args"]["scopes"].as_array().unwrap();
        assert!(scopes.contains(&json!(MESSAGES)));
        // Refusing keeps the call working.
        v.message(&json!({"evt":"ERROR","nonce":"authorize#1","data":{"code":5000}}));
        assert_eq!(told(&mut v)[0]["state"], "ready");
        let mut data = json!({"title":"Al","body":"Hi","icon_url":"https://example.com/a.png"});
        v.message(&json!({"cmd":"DISPATCH","evt":"NOTIFICATION_CREATE","data":data}));
        assert!(!v.out.iter().any(|o| matches!(o, Out::Picture(..))));
        assert_eq!(
            told(&mut v),
            [json!({"message":{"title":"Al","body":"Hi","icon":null}})]
        );
        data["icon_url"] = json!("https://cdn.discordapp.com/avatars/1/a.jpg");
        v.message(&json!({"cmd":"DISPATCH","evt":"NOTIFICATION_CREATE","data":data}));
        assert!(v.out.iter().any(|o| matches!(o, Out::Picture(..))));
    }

    #[test]
    fn one_person_can_be_turned_down() {
        let mut v = joined();
        v.command(&json!({"op":"person","id":"7","volume":900}));
        assert_eq!(sent(&mut v)[0]["args"], json!({"user_id":"7","volume":200}));
        v.command(&json!({"op":"person","id":"7","mute":true}));
        assert_eq!(sent(&mut v)[0]["args"], json!({"user_id":"7","mute":true}));
    }

    #[test]
    fn secrets_are_long_and_new_each_time() {
        let (a, b) = (secret().unwrap(), secret().unwrap());
        assert!(a.0 != b.0 && a.0.len() == 64 && a.1.len() == 43);
        assert_eq!(encode(&[("a", "b c&"), ("d", "e")]), "a=b+c%26&d=e");
    }

    #[test]
    fn frames_survive_a_round_trip() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        rt.block_on(async {
            let (mut a, mut b) = tokio::io::duplex(64);
            let body = vec![7u8; 5000];
            let copy = body.clone();
            let write = tokio::spawn(async move { send(&mut a, FRAME, &copy).await });
            assert_eq!(receive(&mut b).await.unwrap(), (FRAME, body));
            write.await.unwrap().unwrap();
        });
    }

    #[test]
    fn it_gives_up_until_it_is_asked_again() {
        const QUICK: [Duration; 2] = [Duration::from_millis(1); 2];
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let count = std::cell::Cell::new(0);
        let (tx, mut commands) = unbounded_channel();
        rt.block_on(async {
            let open = async || {
                count.set(count.get() + 1);
                None
            };
            let person = async {
                // A busy computer may need longer, and none may follow.
                let settled = async |least| {
                    let until = std::time::Instant::now() + Duration::from_secs(20);
                    while count.get() < least && std::time::Instant::now() < until {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    count.get()
                };
                assert_eq!(settled(3).await, 3);
                tx.send(json!({"op":"connect"})).unwrap();
                assert_eq!(settled(6).await, 6);
                drop(tx)
            };
            tokio::join!(keep("1", &mut commands, Tries::new(&QUICK), open), person);
        });
    }
}
