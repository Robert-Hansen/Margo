use super::{
    Message, login,
    shelves::{self, find, valid_id},
    transport,
};
use margo_player_engine::id;
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::{
    sync::{Arc, Condvar, Mutex, mpsc::Sender},
    time::Duration,
};
use ytmusic_api::InnerTubeClient;

pub(super) type Account = Arc<InnerTubeClient>;

/// A signed-in account. YouTube replaces parts of a login within the hour, so the
/// client in here changes while the account stays the same.
pub struct Login {
    state: Mutex<State>,
    wake: Condvar,
    ask: Sender<Message>,
}

struct State {
    client: Account,
    session: login::Session,
    /// Counts new clients.
    version: u64,
    /// Counts finished renewals, including failed ones.
    answers: u64,
}

impl Login {
    pub(super) fn new(client: Account, session: login::Session, ask: Sender<Message>) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                client,
                session,
                version: 0,
                answers: 0,
            }),
            wake: Condvar::new(),
            ask,
        })
    }

    fn client(&self) -> (u64, Account) {
        let state = self.state.lock().unwrap();
        (state.version, state.client.clone())
    }

    pub(super) fn session(&self) -> login::Session {
        self.state.lock().unwrap().session.clone()
    }

    /// Ask for a new client and wait for it. `seen` is the version that stopped working.
    fn renew(&self, seen: u64, patience: Duration) -> Option<Account> {
        let state = self.state.lock().unwrap();
        if state.version == seen {
            let before = state.answers;
            self.ask.send(Message::Lapsed).ok()?;
            let (state, _) = self
                .wake
                .wait_timeout_while(state, patience, |s| s.answers == before)
                .unwrap();
            return (state.version != seen).then(|| state.client.clone());
        }
        Some(state.client.clone())
    }

    /// Answer everyone who waits in [`Self::renew`].
    pub(super) fn settle(&self, renewed: Option<(Account, login::Session)>) {
        let mut state = self.state.lock().unwrap();
        if let Some((client, session)) = renewed {
            (state.client, state.session) = (client, session);
            state.version += 1;
        }
        state.answers += 1;
        self.wake.notify_all();
    }
}

/// Every reply says whether YouTube still knows who is asking.
fn signed_out(reply: &Value) -> bool {
    reply
        .pointer("/responseContext/serviceTrackingParams")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s["params"].as_array())
        .flatten()
        .any(|p| p["key"] == "logged_in" && p["value"] == "0")
}

const PATIENCE: Duration = Duration::from_secs(50);

pub type Session = Option<Arc<Login>>;
pub type Result<T> = std::result::Result<T, &'static str>;
const SILENT: &str = id!("player-silent");
pub const ORIGIN: &str = "https://music.youtube.com";

/// How the player request describes itself. YouTube returns complete, plain AAC
/// files to these. The definitions follow yt-dlp's public domain client table
/// (yt_dlp/extractor/youtube/_base.py). Check there first if playback stops working.
struct Profile {
    name: &'static str,
    number: &'static str,
    version: &'static str,
    device: &'static str,
    system: &'static str,
    system_version: &'static str,
    agent: &'static str,
}

const PROFILES: [Profile; 2] = [
    Profile {
        name: "VISIONOS",
        number: "101",
        version: "1.02",
        device: "RealityDevice17,1",
        system: "visionOS",
        system_version: "26.5.23O471",
        agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
    },
    // Songs marked as made for kids are missing from the first one.
    Profile {
        name: "IOS_PRODUCER",
        number: "92",
        version: "0.147.945",
        device: "iPhone16,2",
        system: "iPhone",
        system_version: "18.3.2.22D82",
        agent: "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
    },
];

#[derive(Clone)]
pub struct Service {
    pub http: Client,
    pub rt: tokio::runtime::Handle,
    pub session: Session,
    /// The visitor ID YouTube gave this player. Like a cookie, it is returned with
    /// each request. It is kept for the whole run and never replaced after a refusal.
    pub visitor: Arc<std::sync::OnceLock<String>>,
}

impl Service {
    fn visitor(&self) -> &str {
        if self.visitor.get().is_none()
            && let Ok(reply) = self.guest("browse", json!({"browseId":"FEmusic_home"}))
            && let Some(id) = reply
                .pointer("/responseContext/visitorData")
                .and_then(Value::as_str)
        {
            let _ = self.visitor.set(id.into());
        }
        self.visitor.get().map_or("", String::as_str)
    }

    fn post(&self, op: &str, params: Value) -> Result<Value> {
        match &self.session {
            Some(login) => {
                use ytmusic_api::ApiError::Http;

                let (version, client) = login.client();
                let reply = self.rt.block_on(client.post(op, params.clone()));
                let lapsed = match &reply {
                    Ok(v) => signed_out(v),
                    Err(e) => matches!(
                        e,
                        Http {
                            status: 401 | 403,
                            ..
                        }
                    ),
                };
                if lapsed && let Some(client) = login.renew(version, PATIENCE) {
                    return self
                        .rt
                        .block_on(client.post(op, params))
                        .map_err(|_| SILENT);
                }
                reply.map_err(|_| SILENT)
            }
            None => self.guest(op, params),
        }
    }

    /// Notice a login that stopped working, and wait until it is renewed.
    pub fn check(&self) {
        if self.session.is_some() {
            let _ = self.post("account/account_menu", json!({}));
        }
    }

    /// The rating of a song, after changing it to `new` if one is given.
    pub fn rating(&self, id: &str, new: Option<&str>) -> Option<String> {
        let login = self.session.as_ref()?;
        let ask = |client: Account| match new {
            Some(new) => self
                .rt
                .block_on(client.rate_track(id, new))
                .ok()
                .map(|_| new.to_string()),
            None => self.rt.block_on(client.get_like_status(id)).ok().flatten(),
        };
        let (version, client) = login.client();
        ask(client).or_else(|| {
            // This reply does not say why it is empty.
            self.check();
            let (now, client) = login.client();
            (now != version).then(|| ask(client))?
        })
    }

    /// Add a song to the account's YouTube history, which recommendations learn from.
    /// YouTube ignores this while the account's history is paused.
    pub fn listened(&self, id: &str) -> bool {
        self.report(id).is_some()
    }

    fn report(&self, id: &str) -> Option<()> {
        use std::hash::{BuildHasher, RandomState};

        let login = self.session.as_ref().filter(|_| valid_id(id))?;
        let day = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .ok()?
            .as_secs()
            / 86400;
        let ask = json!({"videoId":id,"playbackContext":{"contentPlaybackContext":{"signatureTimestamp":day - 1}}});
        let reply = self.post("player", ask).ok()?;
        let link = reply.pointer("/playbackTracking/videostatsPlaybackUrl/baseUrl")?;
        let mut url = reqwest::Url::parse(link.as_str()?).ok()?;
        // The login goes along, so the address has to be YouTube's own.
        if url.scheme() != "https" || !url.host_str()?.ends_with(".youtube.com") {
            return None;
        }
        // Every play has its own random name.
        let play = format!("{:016x}", RandomState::new().hash_one(id));
        url.query_pairs_mut()
            .append_pair("ver", "2")
            .append_pair("c", "WEB_REMIX")
            .append_pair("cpn", &play);
        let request = login.session().sign(self.http.get(url))?;
        let reply = request.timeout(Duration::from_secs(15)).send().ok()?;
        reply.status().is_success().then_some(())
    }

    fn guest(&self, op: &str, mut params: Value) -> Result<Value> {
        params["context"] = ytmusic_api::build_context()["context"].take();
        self.http
            .post(format!("{ORIGIN}/youtubei/v1/{op}"))
            .header("Origin", ORIGIN)
            .json(&params)
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.json())
            .map_err(|_| SILENT)
    }

    /// Ask for a song's stream as one of the [`PROFILES`]. The account session is
    /// never sent here, so playback cannot affect it.
    fn player(&self, id: &str, profile: &Profile) -> Result<Value> {
        const ERROR: &str = id!("player-no-answer");
        let reply = self
            .http
            .post("https://www.youtube.com/youtubei/v1/player")
            .header("User-Agent", profile.agent)
            .header("X-YouTube-Client-Name", profile.number)
            .header("X-YouTube-Client-Version", profile.version)
            .header("X-Goog-Visitor-Id", self.visitor())
            .json(&json!({
                "videoId":id,
                "contentCheckOk":true,
                "context":{"client":{
                    "clientName":profile.name,"clientVersion":profile.version,
                    "deviceMake":"Apple","deviceModel":profile.device,
                    "osName":profile.system,"osVersion":profile.system_version,
                    "userAgent":profile.agent,"hl":"en","visitorData":self.visitor()
                }}
            }))
            .timeout(Duration::from_secs(12))
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.json::<Value>())
            .map_err(|e| {
                if e.is_status() {
                    ERROR
                } else {
                    transport::LOST
                }
            })?;
        match reply.pointer("/videoDetails/videoId") {
            Some(found) if found != id => Err(id!("player-different-song")),
            _ => Ok(reply),
        }
    }

    pub fn media(&self, id: &str, duration: impl FnOnce(u64)) -> Result<transport::Song> {
        if !valid_id(id) {
            return Err(id!("player-invalid-song"));
        }
        let mut problem = transport::UNSUPPORTED;
        for (n, profile) in PROFILES.iter().enumerate() {
            let attempt = self.player(id, profile).and_then(|reply| {
                let (url, size) = transport::select(&reply)?;
                if transport::is_limited(&self.http, &url, size, profile.agent)? {
                    let song = transport::Song::segmented(&self.http, &reply, profile.agent)?;
                    return Ok((reply, song));
                }
                let song = transport::Song::open(&self.http, url, size, profile.agent)?;
                Ok((reply, song))
            });
            match attempt {
                Ok((reply, mut song)) => {
                    if let Some(seconds) = reply
                        .pointer("/videoDetails/lengthSeconds")
                        .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
                        .filter(|s| *s > 0)
                    {
                        duration(seconds);
                    }
                    song.loudness = reply
                        .pointer("/playerConfig/audioConfig/perceptualLoudnessDb")
                        .and_then(Value::as_f64)
                        .map(|db| db + 14.);
                    return Ok(song);
                }
                // Asking again in another way would be one more reason to doubt this player.
                Err(transport::PAUSED) => return Err(transport::PAUSED),
                // The first profile covers nearly everything, so its reason is the useful one.
                Err(reason) if n == 0 => problem = reason,
                Err(_) => {}
            }
        }
        Err(problem)
    }

    fn browse(&self, id: &str) -> Result<Value> {
        self.post("browse", json!({"browseId":id}))
    }

    /// Follow a list until `limit` items. Returns the token for what is left.
    fn follow(
        &self,
        first: (Vec<Value>, Option<String>),
        limit: usize,
        parse: fn(&Value) -> Vec<Value>,
    ) -> (Vec<Value>, Option<String>) {
        let (mut rows, mut next) = first;
        while rows.len() < limit
            && let Some(token) = next.clone()
        {
            // Keep what was loaded, and the token to try again, if a page fails.
            let Ok(page) = self.post("browse", json!({"continuation":token})) else {
                break;
            };
            let found = parse(&page);
            next = shelves::more(&page).map(str::to_owned);
            if found.is_empty() {
                break;
            }
            rows.extend(found);
        }
        (rows, next)
    }

    fn library(&self, id: &str) -> Result<Vec<Value>> {
        if self.session.is_none() {
            return Err(id!("player-sign-in-library"));
        }
        let parse = |v: &Value| {
            let mut rows = shelves::rows(v, usize::MAX);
            rows.retain(|r| r["list"] == true);
            rows.iter_mut().for_each(|r| r["section"] = json!(""));
            rows
        };
        let page = self.browse(id)?;
        let next = shelves::more(&page["contents"]).map(str::to_owned);
        Ok(self.follow((parse(&page), next), 1000, parse).0)
    }

    fn home(&self, mood: &str, extra: &dyn Fn(Value) -> bool) -> Result<Vec<Value>> {
        const SHELF: usize = 12;
        const TOTAL: usize = 60;
        let mut ask = json!({"browseId":"FEmusic_home"});
        if !mood.is_empty() {
            ask["params"] = json!(mood);
        }
        let page = self.post("browse", ask)?;
        extra(json!({"chips":shelves::chips(&page)}));
        let next = shelves::more(&page["contents"]).map(str::to_owned);
        let parse = |v: &Value| shelves::rows(v, SHELF);
        let (mut rows, _) = self.follow((parse(&page), next), TOTAL, parse);
        rows.truncate(TOTAL);
        Ok(rows)
    }

    fn playlist(
        &self,
        id: &str,
        token: Option<&str>,
        extra: &dyn Fn(Value) -> bool,
    ) -> Result<Vec<Value>> {
        // Liked Music loads page by page. Other playlists open as a queue at once.
        let liked = id == "LM";
        if liked && self.session.is_none() {
            return Err(id!("player-sign-in-liked"));
        }
        let limit = if liked { 1 } else { 200 };
        let first = if let Some(token) = token {
            (vec![], Some(token.to_owned()))
        } else {
            let page = self.browse(&if id.starts_with("VL") {
                id.to_owned()
            } else {
                format!("VL{id}")
            })?;
            extra(json!({"front":shelves::front(&page)}));
            // The page can also hold suggestions, which are not part of the list.
            let shelf = find(&page, "musicPlaylistShelfRenderer").unwrap_or(&Value::Null);
            (
                shelves::songs(&shelf["contents"]),
                shelves::more(shelf).map(str::to_owned),
            )
        };
        let (mut rows, next) = self.follow(first, limit, shelves::songs);
        if liked {
            extra(json!({"next":next}));
        } else {
            rows.truncate(limit);
        }
        Ok(rows)
    }

    /// Rows for a page. `extra` receives details that arrive beside them.
    pub fn rows(&self, m: &Value, extra: &dyn Fn(Value) -> bool) -> Result<Vec<Value>> {
        let q = m["q"].as_str().unwrap_or_default();
        match m["op"].as_str().unwrap_or_default() {
            "search" => {
                let kind = m["kind"].as_str().unwrap_or_default();
                if kind == "all" {
                    let found = self.post("search", json!({"query":q}))?;
                    return Ok(shelves::results(&found["contents"]));
                }
                let found = self.post("search", json!({"query":q,"params":tab(kind)}))?;
                Ok(if matches!(kind, "albums" | "artists" | "playlists") {
                    let mut rows = shelves::rows(&found["contents"], usize::MAX);
                    rows.retain(|r| r["list"] == true);
                    rows.iter_mut().for_each(|r| r["section"] = json!(""));
                    rows
                } else {
                    shelves::songs(&found["contents"])
                })
            }
            "home" => self.home(q, extra),
            "charts" => {
                let rows = shelves::rows(&self.browse("FEmusic_charts")?, 40);
                if rows.is_empty() {
                    return self.home("", extra);
                }
                Ok(rows)
            }
            "library" | "saved" => self.library("FEmusic_liked_playlists"),
            "albums" => self.library("FEmusic_liked_albums"),
            "artists" => self.library("FEmusic_library_corpus_artists"),
            "playlist" => self.playlist(q, m["more"].as_str(), extra),
            "album" => {
                let page = self.browse(q)?;
                extra(json!({"front":shelves::front(&page)}));
                Ok(shelves::album(&page, q))
            }
            "artist" => {
                let page = self.browse(q)?;
                extra(json!({"front":shelves::artist(&page)}));
                Ok(shelves::rows(&page, 30))
            }
            _ => Err(id!("player-no-section")),
        }
    }

    /// What people search for that starts like this.
    pub fn suggest(&self, q: &str) -> Vec<String> {
        self.post("music/get_search_suggestions", json!({"input":q}))
            .map(|page| shelves::suggestions(&page))
            .unwrap_or_default()
    }

    /// Songs that go well with this one.
    pub fn radio(&self, id: &str) -> Result<Vec<Value>> {
        let list = format!("RDAMVM{id}");
        let page = self.post(
            "next",
            json!({"videoId":id,"playlistId":list,"params":"wAEB","isAudioOnly":true}),
        )?;
        Ok(shelves::queue(&page))
    }

    /// Add a song to one of the account's playlists. YouTube refuses a song that is
    /// already in it.
    pub fn add(&self, playlist: &str, id: &str) -> bool {
        if self.session.is_none() || !valid_id(id) {
            return false;
        }
        let playlist = playlist.strip_prefix("VL").unwrap_or(playlist);
        let change = json!({"playlistId":playlist,"actions":[{"action":"ACTION_ADD_VIDEO","addedVideoId":id}]});
        self.post("browse/edit_playlist", change)
            .is_ok_and(|reply| reply["status"] == "STATUS_SUCCEEDED")
    }

    pub fn metadata(&self, id: &str) -> Option<Value> {
        shelves::details(&self.post("next", json!({"videoId":id})).ok()?)
    }

    /// Timed lyrics come from LRCLIB when a length is given, plain ones otherwise.
    pub fn lyrics(&self, m: &Value) -> Value {
        let id = m["id"].as_str().unwrap_or_default();
        let len = m["len"].as_u64().unwrap_or(0).min(86400);
        let found = if len > 0 {
            self.lrclib(m, len)
        } else {
            Ok(None)
        };
        if let Ok(Some(v)) = &found {
            let timed = margo_player_engine::catalog::timed_lines(
                v["syncedLyrics"].as_str().unwrap_or_default(),
            );
            if !timed.is_empty() {
                return json!({"timed":timed,"lyrics":""});
            }
        }
        let text = |v: &Value| v["plainLyrics"].as_str().map(str::to_owned);
        let plain = match found.as_ref().ok().and_then(|v| text(v.as_ref()?)) {
            Some(plain) => Ok(Some(plain)),
            None => self.plain_lyrics(id),
        };
        match plain {
            Ok(Some(plain)) => json!({"lyrics":plain}),
            Ok(None) if found.is_ok() => json!({"lyrics":""}),
            // Nobody knows yet whether this song has any.
            _ => json!({"unanswered":"lyrics"}),
        }
    }

    fn lrclib(&self, m: &Value, len: u64) -> Result<Option<Value>> {
        let given = |name: &str| m[name].as_str().filter(|s| !s.is_empty());
        let (Some(song), Some(artist)) = (given("song"), given("artist")) else {
            return Ok(None);
        };
        let get = |path: &str, extra: &[(&str, &str)]| {
            let mut url = reqwest::Url::parse("https://lrclib.net/api/")
                .and_then(|url| url.join(path))
                .map_err(|_| SILENT)?;
            url.query_pairs_mut()
                .append_pair("track_name", song)
                .append_pair("artist_name", artist)
                .extend_pairs(extra);
            let reply = self
                .http
                .get(url)
                .header("User-Agent", "margo")
                .timeout(Duration::from_secs(8))
                .send()
                .and_then(|r| r.error_for_status())
                .and_then(|r| r.json::<Value>());
            match reply {
                Ok(v) => Ok(Some(v)),
                Err(e) if e.status() == Some(reqwest::StatusCode::NOT_FOUND) => Ok(None),
                Err(_) => Err(SILENT),
            }
        };
        let has = |v: &Value| v["syncedLyrics"].is_string() || v["plainLyrics"].is_string();
        let exact = get("get", &[("duration", &len.to_string())])?;
        if let Some(v) = exact.filter(has) {
            return Ok(Some(v));
        }
        // Another release of the song fits only when its length is close.
        let all = get("search", &[])?;
        let near = |v: &&Value| {
            has(v)
                && v["duration"]
                    .as_f64()
                    .is_some_and(|d| (d - len as f64).abs() <= 3.)
        };
        let all = all.as_ref().and_then(Value::as_array);
        let near = all.into_iter().flatten().filter(near);
        Ok(near.max_by_key(|v| v["syncedLyrics"].is_string()).cloned())
    }

    fn plain_lyrics(&self, id: &str) -> Result<Option<String>> {
        let page = self.post("next", json!({"videoId":id}))?;
        let link = || {
            let tabs = find(&page, "watchNextTabbedResultsRenderer")?["tabs"].as_array()?;
            tabs.iter().find_map(|t| {
                let to = &t["tabRenderer"]["endpoint"]["browseEndpoint"];
                (find(to, "pageType")? == "MUSIC_PAGE_TYPE_TRACK_LYRICS")
                    .then(|| to["browseId"].as_str())?
            })
        };
        let Some(link) = link() else {
            return Ok(None);
        };
        let page = self.browse(link)?;
        let words = find(&page, "musicDescriptionShelfRenderer")
            .map(|shelf| shelves::text(&shelf["description"]));
        Ok(words.filter(|w| !w.is_empty()))
    }

    /// Channels this Google account can use.
    pub fn channels(&self) -> Vec<Value> {
        fn walk(v: &Value, out: &mut Vec<Value>) {
            match v {
                Value::Object(o) => {
                    if let Some(a) = o.get("accountItem") {
                        let name = shelves::text(&a["accountName"]);
                        if !name.is_empty() && a["isDisabled"] != true {
                            let handle = shelves::text(&a["channelHandle"]);
                            out.push(json!({"name":name,"active":a["isSelected"]==true,
                                "handle":(!handle.is_empty()).then_some(handle),
                                "page":find(a,"pageIdToken").map(|t|&t["pageId"])}));
                        }
                        return;
                    }
                    o.values().for_each(|x| walk(x, out));
                }
                Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                _ => {}
            }
        }

        let mut out = Vec::new();
        if self.session.is_some()
            && let Ok(v) = self.post("account/accounts_list", json!({}))
        {
            walk(&v, &mut out);
        }
        out
    }

    pub fn art(&self, link: &str, size: u32) -> Option<String> {
        use std::io::Read;

        let url = reqwest::Url::parse(link).ok()?;
        let host = url.host_str()?;
        if url.scheme() != "https"
            || ![".ytimg.com", ".googleusercontent.com", ".ggpht.com"]
                .iter()
                .any(|end| host.ends_with(end))
        {
            return None;
        }
        let mut bytes = Vec::new();
        self.http
            .get(url)
            .send()
            .ok()?
            .error_for_status()
            .ok()?
            .take(4_000_000)
            .read_to_end(&mut bytes)
            .ok()?;
        margo_player_engine::pixels(&bytes, size)
    }
}

/// Selects one tab of the search page. The tab is a small record with a number for
/// each kind of result, followed by the parts of the page that may be shown.
fn tab(kind: &str) -> String {
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    let field = match kind {
        "videos" => 0x10,
        "albums" => 0x18,
        "artists" => 0x20,
        "playlists" => 0x28,
        _ => 0x08,
    };
    let mut bytes = vec![0x12, 0x05, 0x8a, 0x01, 0x02, field, 0x01, 0x6a, 0x0c];
    for part in [14, 10, 3, 4, 9, 5] {
        bytes.extend([0x10, part])
    }
    STANDARD.encode(bytes)
}

#[cfg(test)]
mod search_test {
    use super::*;

    #[test]
    fn search_tabs() {
        assert_eq!(tab("songs"), "EgWKAQIIAWoMEA4QChADEAQQCRAF");
        assert_ne!(tab("albums"), tab("artists"));
    }

    #[test]
    #[ignore = "needs a network connection"]
    fn searches_every_tab() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let service = Service {
            http: reqwest::blocking::Client::new(),
            rt: rt.handle().clone(),
            session: None,
            visitor: Default::default(),
        };
        for kind in ["all", "songs", "videos", "albums", "artists", "playlists"] {
            let ask = json!({"op":"search","q":"daft punk","kind":kind});
            let rows = service.rows(&ask, &|_| true).unwrap();
            println!("{kind}: {} {:?}", rows.len(), rows.first());
        }
        for (op, q) in [
            ("album", "MPREb_K8qWMWVqXGi"),
            ("playlist", "PLZ0oqv-_vPEM"),
        ] {
            let front = std::cell::RefCell::new(Value::Null);
            let keep = |v: Value| {
                front.replace(v["front"].clone());
                true
            };
            let rows = service.rows(&json!({"op":op,"q":q}), &keep).unwrap();
            println!("{op}: {} {}", rows.len(), front.borrow());
            assert!(front.borrow()["title"] != "" && front.borrow()["by"] != "");
        }
        let ask = json!({"op":"search","q":"daft punk","kind":"artists"});
        let found = service.rows(&ask, &|_| true).unwrap();
        let front = std::cell::RefCell::new(Value::Null);
        let keep = |v: Value| {
            front.replace(v["front"].clone());
            true
        };
        let ask = json!({"op":"artist","q":found[0]["id"]});
        let rows = service.rows(&ask, &keep).unwrap();
        println!("artist: {} {}", rows.len(), front.borrow());
        assert!(front.borrow()["title"] != "" && front.borrow()["art"] != "");
        let words = service.suggest("daft pu");
        println!("{words:?}");
        assert!(words.len() > 2);
    }
}

#[cfg(test)]
mod login_test {
    use super::*;
    use std::sync::mpsc::channel;

    fn session(cookie: &str) -> login::Session {
        login::Session::read(cookie)
    }

    #[test]
    fn knows_when_youtube_forgot_the_account() {
        let reply = |value: &str| {
            json!({"responseContext":{"serviceTrackingParams":[
                {"service":"CSI","params":[{"key":"c","value":"WEB_REMIX"}]},
                {"service":"GFEEDBACK","params":[{"key":"logged_in","value":value}]}
            ]}})
        };
        assert!(signed_out(&reply("0")));
        assert!(!signed_out(&reply("1")));
        assert!(!signed_out(&json!({})));
    }

    #[test]
    fn requests_wait_for_a_renewed_login() {
        let (ask, asked) = channel();
        let old = session("SAPISID=a");
        let login = Login::new(old.client().unwrap(), old, ask);
        let wait = Duration::from_secs(5);
        std::thread::scope(|scope| {
            let jobs = [(); 3].map(|_| scope.spawn(|| login.renew(0, wait).is_some()));
            for _ in 0..3 {
                assert!(matches!(asked.recv().unwrap(), Message::Lapsed));
            }
            let new = session("SAPISID=b");
            login.settle(Some((new.client().unwrap(), new)));
            assert!(jobs.into_iter().all(|j| j.join().unwrap()));
        });
        assert_eq!(login.session().cookie, "SAPISID=b");
        // Someone who still holds the old client gets the new one without asking.
        assert!(login.renew(0, wait).is_some());
        assert!(asked.try_recv().is_err());
        // A failed renewal answers too.
        std::thread::scope(|scope| {
            let job = scope.spawn(|| login.renew(1, wait).is_none());
            asked.recv().unwrap();
            login.settle(None);
            assert!(job.join().unwrap());
        });
        assert!(login.renew(1, Duration::from_millis(20)).is_none());
    }

    /// Reports the song that is already on top of the history, so nothing new is added.
    #[test]
    #[ignore = "needs a signed-in Margo and a network connection"]
    fn plays_reach_the_account_history() {
        use margo_player_engine::vault;

        let rt = tokio::runtime::Runtime::new().unwrap();
        let session = session(&vault::Vault(vault::SERVICE).load().unwrap().unwrap());
        let client = session.client().unwrap();
        let last = rt.block_on(client.get_history()).unwrap();
        println!("history songs: {}", last.len());
        let service = Service {
            http: Client::new(),
            rt: rt.handle().clone(),
            session: Some(Login::new(client, session, channel().0)),
            visitor: Default::default(),
        };
        let id = last.first().map_or("jNQXAC9IVRw", |t| &t.video_id);
        assert!(!last.is_empty() && service.listened(id));
        assert!(!service.listened("not an id"));
    }
}
