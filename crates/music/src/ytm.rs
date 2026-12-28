pub mod alike;
pub mod appearance;
pub mod calm;
mod collection;
pub mod discord;
mod events;
#[cfg(debug_assertions)]
pub mod film;
pub mod lines;
pub mod menu;
pub mod queue;
mod rating;
pub mod search;
pub mod sound;
pub mod stats;
pub mod touch;
mod travel;
mod unanswered;
pub mod undo;

pub use discord::APP_ID as DISCORD_APP;
pub use margo_services_player::ytm::*;

use super::*;
use serde_json::{Value, json};
use std::io::Write;
use touch::Picker;

pub const KIND: usize = kinds::MUSIC;

/// A title as it is shown. The state has the English names of the pages in every language,
/// and what YouTube or the person called something stays as it is.
pub fn heading(title: &str) -> &str {
    match title {
        "Albums" => t!("music-albums"),
        "All" => t!("music-all"),
        "Artists" => t!("music-artists"),
        "Charts" => t!("music-charts"),
        "Home" => t!("music-home"),
        "Library" => t!("music-library"),
        "Liked Music" => t!("music-liked-music"),
        "Playlists" => t!("music-playlists"),
        "Queue" => t!("music-queue"),
        "Radio" => t!("music-radio"),
        "Search" => t!("music-search-page"),
        "Songs" => t!("music-songs"),
        _ => title,
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub rating_id: String,
    pub explicit: bool,
    pub rank: usize,
    pub song: String,
    pub main_artist: String,
    pub title: String,
    pub artist: String,
    pub len: u64,
    pub art: String,
    pub list: bool,
    pub album: bool,
    pub artist_page: bool,
    pub album_title: String,
    pub album_id: Option<String>,
    pub artist_id: Option<String>,
    pub section: String,
}

/// What the page of an album or a playlist says about it.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Front {
    pub title: String,
    pub by: String,
    pub year: String,
    #[serde(skip)]
    pub cover: Option<rune::Pixels>,
}

pub fn local_audio() -> bool {
    local_folder().is_some()
}

pub fn prefs_file() -> &'static str {
    if local_audio() {
        "deck-audio-preferences.json"
    } else {
        "music-preferences.json"
    }
}

#[derive(Default, PartialEq)]
pub enum Playback {
    #[default]
    Idle,
    Ready,
    Loading,
    Playing,
    Paused,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum LibraryTab {
    #[default]
    Playlists,
    Albums,
    Artists,
}

#[derive(serde::Deserialize)]
pub struct MusicChannel {
    pub handle: Option<String>,
    pub name: String,
    pub page: Option<String>,
    pub active: bool,
}

#[derive(Clone)]
pub struct MusicPage {
    pub op: &'static str,
    pub q: String,
    pub title: String,
    pub filter: String,
}

#[derive(Default)]
pub struct State {
    pub category: Category,
    pub settings_query: rune::TextEdit,
    pub discord_name: rune::TextEdit,
    /// What the worker last said about its connection to Discord.
    pub discord_link: String,
    pub last_presence: Option<(u64, bool)>,
    pub location: Option<MusicPage>,
    pub back: Vec<MusicPage>,
    /// Where the page came from: 1 after going on, -1 after going back, 0 beside the last one.
    pub way: f32,
    pub front: Option<Front>,
    pub forward: Vec<MusicPage>,
    pub library_query: rune::TextEdit,
    pub picker: Option<Picker>,
    pub held: Option<menu::Held>,
    /// The radio being fetched, by number and first song.
    pub radio: Option<(u64, Item)>,
    pub sleep: Option<sound::Sleep>,
    /// The choice in `sound::SLEEP` that the timer runs for.
    pub sleep_choice: usize,
    /// The lowered volume while the sleep timer runs out.
    pub ducked: Option<f32>,
    /// How much of the volume the sleep timer and a conversation take away.
    pub dozed: f32,
    pub hushed: f32,
    pub hush_step: Option<Instant>,
    /// A widget shows the lyrics.
    pub verse: bool,
    /// The last request for similar songs, and the song it was for.
    pub similar: Option<(u64, String)>,
    /// Similar songs and lyrics that nobody answered about.
    pub unlike: unanswered::Unanswered,
    pub unsung: unanswered::Unanswered,
    pub more_count: u64,
    pub alike: alike::Alike,
    pub calm: calm::Calm,
    /// Songs that can still be brought back into the queue.
    pub removed: Option<undo::Removed>,
    /// What the engine last heard about the next song: this song, the next one, the fade.
    pub lined_up: Option<(u64, Option<String>, u8)>,
    /// How far a finger has pulled Now Playing open.
    pub pulled: Option<f32>,
    pub stats: stats::Stats,
    pub channels: Vec<MusicChannel>,
    pub channel_epoch: u64,
    pub switching: bool,
    pub library_tab: LibraryTab,
    pub initialized: bool,
    pub home_loaded: bool,
    pub lyric_token: u64,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub ratings: std::collections::HashMap<String, Rating>,
    pub serial: u64,
    pub liked_view: bool,
    pub more: Option<String>,
    pub appending: bool,
    pub open: bool,
    pub prefs: Preferences,
    pub settings: bool,
    pub confirm: bool,
    /// Whether the places on the left show their names. The shape of the screen decides
    /// until someone does.
    pub named: Option<bool>,
    pub sidebar_motion: Option<(Instant, f32)>,
    pub bright: bool,
    pub spectrum_on: bool,
    pub bands: [f32; 24],
    pub rating_note: Option<(Instant, &'static str)>,
    /// Songs in a row that could not play.
    pub broken: u8,
    pub remove_guard: Option<(Instant, String)>,
    pub saved: Vec<Item>,
    pub fetching: bool,
    pub library_failed: bool,
    pub epoch: u64,
    pub timed: Vec<(u64, String)>,
    /// The line that the lyrics widget showed last.
    pub sung: Option<usize>,
    pub ms: u64,
    pub anchor: Option<Instant>,
    pub transition: Option<(Instant, f32)>,
    pub expanded: bool,
    pub up_next: bool,
    pub lyrics: Option<String>,
    pub asking: bool,
    pub chips: Vec<(String, String)>,
    pub mood: String,
    pub hue: Option<Color>,
    pub engine: Option<Engine>,
    /// When the player was last started, and how often it was since it last stayed.
    pub started: Option<Instant>,
    pub launches: u8,
    pub query: rune::TextEdit,
    pub finder: search::Finder,
    /// Music that played during a crash may go on by itself, once.
    pub resumed: bool,
    pub noted: bool,
    pub keys: bool,
    /// The touch keyboard shows digits and signs.
    pub digits: bool,
    pub account: bool,
    pub rows: Vec<Item>,
    pub queue: Vec<Item>,
    pub source: String,
    pub collection: bool,
    pub index: usize,
    pub position: u64,
    pub cover: Option<rune::Pixels>,
    /// The cover and colour of the song before, until those of this one are there.
    pub past: Option<(rune::Pixels, Option<Color>)>,
    /// 1 when this song came after the last one in the queue, -1 when it came before.
    pub turn: f32,
    /// When this song began, and when its cover came.
    pub began: Option<Instant>,
    pub dressed: Option<Instant>,
    /// When the background got the colours of this song.
    pub lit: Option<Instant>,
    /// Now Playing has room for the lyrics and the queue at once. The page says so as it is
    /// drawn.
    pub wide: std::cell::Cell<bool>,
    /// The song that a finger moves through the queue.
    pub lifted: Option<queue::Lifted>,
    /// Where the queue is on the screen, and how far it is scrolled.
    pub queue_at: ([f32; 4], f32),
    /// The song during which the queue was cleared.
    pub cleared: Option<String>,
    pub thumbs: std::collections::HashMap<String, rune::Pixels>,
    pub muted: bool,
    pub volume: Option<f32>,
    pub seeking: Option<f32>,
    pub g: u64,
    pub request: u64,
    pub playback: Playback,
    pub heading: String,
    pub notice: String,
    pub playback_error: String,
    pub busy: bool,
    pub login: bool,
}

impl State {
    pub fn dismiss(&mut self) {
        self.open = false;
        self.confirm = false;
        self.keys = false;
    }

    pub fn fraction(&self) -> f32 {
        let Some(t) = self.now().filter(|t| t.len > 0) else {
            return 0.;
        };
        self.seeking
            .unwrap_or(self.time_ms() as f32 / (t.len as f32 * 1000.))
            .clamp(0., 1.)
    }

    pub fn missing_metadata(&mut self) {
        if local_audio() {
            return;
        }
        if let Some(t) = self
            .now()
            .filter(|t| t.len == 0 || t.art.is_empty() || t.main_artist.is_empty())
        {
            self.send(json!({"op":"metadata","g":self.g,"id":t.id}))
        }
    }

    pub fn prepare(&mut self) {
        // One that stops at once must not be started again and again.
        const PAUSE: Duration = Duration::from_secs(10);
        if self.initialized || self.started.is_some_and(|at| at.elapsed() < PAUSE) {
            return;
        }
        self.initialized = true;
        if self.absent() {
            self.started = Some(Instant::now());
            self.launches += 1;
            match Engine::start() {
                Ok(e) => {
                    self.engine = Some(e);
                    self.notice.clear();
                    if local_audio() {
                        self.category = Category::Playback;
                    }
                    self.prefs = profiles::json(0, prefs_file()).unwrap_or_default();
                    self.discord_name = rune::TextEdit::new(self.prefs.discord.app_name.clone());
                    self.preferences()
                }
                Err(_) => {
                    self.notice = if local_audio() {
                        t!("music-check-folder")
                    } else {
                        t!("music-part-missing")
                    }
                    .into()
                }
            }
        }
    }

    /// Whether the player should run and does not.
    pub fn absent(&self) -> bool {
        !cfg!(any(test, feature = "testing")) && !shows::on() && self.engine.is_none()
    }

    /// Start the player at once, because the person wants something from it.
    pub fn start_again(&mut self) {
        if self.engine.is_none() {
            self.initialized = false;
            self.started = None;
            self.launches = 0
        }
        self.prepare()
    }

    /// Whether the sound is on its way. After an error it waits for the network instead.
    pub fn loads(&self) -> bool {
        self.playback == Playback::Loading && self.playback_error.is_empty()
    }

    /// Whether a touch on the main key stops the music.
    pub fn runs(&self) -> bool {
        matches!(self.playback, Playback::Playing | Playback::Loading)
    }

    /// Whether someone is signed in, while the engine runs.
    pub fn signed_in(&self) -> Option<bool> {
        self.engine.as_ref().map(|_| self.account)
    }

    pub fn show_account(&mut self) {
        self.launch();
        self.expanded = false;
        self.settings = true;
        self.category = Category::Account
    }

    pub fn level(&self) -> f32 {
        if self.muted {
            0.
        } else {
            self.volume.unwrap_or(0.55)
        }
    }

    pub fn set_level(&mut self, v: f32) {
        let level = v.clamp(0., 1.);
        if level == self.level() {
            return;
        }
        self.muted = level == 0.;
        if !self.muted {
            self.volume = Some(level)
        }
        self.send(json!({"op":"volume","value":level}))
    }

    pub fn now(&self) -> Option<&Item> {
        self.queue.get(self.index)
    }

    pub fn snapshot(&self) -> Value {
        json!({"op":"remember","source":self.source,"queue":self.queue,"index":self.index,"ms":self.ms,"volume":self.volume,"muted":self.muted,"shuffle":self.shuffle,"repeat":self.repeat})
    }

    pub fn remember(&mut self) {
        if self.now().is_some() && self.engine.is_some() {
            self.send(self.snapshot())
        }
    }

    /// Keep a note of whether music plays, for a start after a crash.
    pub fn note_playing(&mut self) {
        let plays = matches!(self.playback, Playback::Playing | Playback::Loading);
        // Until the old queue is back, the note of the crash still counts.
        let waits = guard::music_was_on() && !self.resumed;
        if self.engine.is_some() && self.noted != plays && !waits {
            self.noted = plays;
            guard::note_music(plays)
        }
    }

    /// Says whether there was news from the player.
    pub fn tick(&mut self) -> bool {
        let mut news = false;
        while let Some(v) = self.engine.as_ref().and_then(|e| e.events.try_recv().ok()) {
            self.receive(v);
            news = true
        }
        // A player that stopped by itself comes back without a touch.
        if self.launches > 0 && self.engine.is_none() {
            self.prepare()
        }
        self.load_recent();
        self.follow_typing();
        self.note_playing();
        self.doze();
        self.keep_going();
        self.line_up();
        self.find_alike();
        self.forget_removed();
        self.settle_down();
        self.stats.save(false);
        self.sync_presence(false);
        self.sync_spectrum();
        news
    }

    /// Note `at` milliseconds of the current song as listened to.
    pub fn count(&mut self, at: u64) {
        let Some(t) = self.queue.get(self.index).filter(|_| !local_audio()) else {
            return;
        };
        let day = chrono::Local::now().date_naive();
        let played = self.stats.heard(self.g, at, t, day);
        if played && self.account && self.prefs.history {
            let event = json!({"op":"history","id":t.id});
            self.send(event)
        }
    }
}

pub fn art_color(v: &Value) -> Option<(Color, bool)> {
    let raw = v["cover"].as_str()?;
    let mut rgb = [0f32; 3];
    for i in (0..256 * 256).step_by(113) {
        for c in 0..3 {
            let offset = i * 8 + c * 2;
            rgb[c] += u8::from_str_radix(&raw[offset..offset + 2], 16).ok()? as f32;
        }
    }
    let [r, g, b] = rgb;
    let angle = (1.732 * (g - b))
        .atan2(2. * r - g - b)
        .to_degrees()
        .rem_euclid(360.);
    Some((
        oklcha(0.34, 0.065, angle, 1.),
        (0.2126 * r + 0.7152 * g + 0.0722 * b) > 0.62 * 581. * 255.,
    ))
}

impl State {
    /// Now Playing shows the lyrics.
    pub fn sings(&self) -> bool {
        self.expanded && (self.wide.get() || !self.up_next)
    }

    /// Now Playing shows the queue.
    pub fn lists(&self) -> bool {
        self.expanded && (self.wide.get() || self.up_next)
    }

    pub fn ask_lyrics(&mut self) {
        let shown = self.sings() || self.verse;
        if shown
            && self.lyrics.is_none()
            && !self.asking
            && let Some(t) = self.now()
            && self.unsung.may_ask(&t.id)
        {
            let token = self.lyric_token + 1;
            let request = json!({"op":"lyrics","g":self.g,"token":token,"id":t.id,"song":if t.song.is_empty(){&t.title}else{&t.song},"artist":if t.main_artist.is_empty(){&t.artist}else{&t.main_artist},"len":if self.prefs.synced||self.verse{t.len}else{0}});
            self.lyric_token = token;
            self.asking = true;
            self.send(request)
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

impl Item {
    pub fn rating_key(&self) -> &str {
        if self.rating_id.is_empty() {
            &self.id
        } else {
            &self.rating_id
        }
    }
}

#[derive(Default)]
pub struct Rating {
    pub version: u64,
    pub liked: bool,
    pub disliked: bool,
    pub generation: u64,
    pub pending: bool,
    pub failed: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub appearance: appearance::Look,
    pub content: appearance::Content,
    pub discord: discord::Sharing,
    pub normalize: u8,
    pub skip: bool,
    pub advance: bool,
    /// Add similar songs when the queue runs out.
    pub endless: bool,
    pub synced: bool,
    pub offset: i32,
    pub eq: sound::Levels,
    /// Seconds two songs overlap.
    pub fade: u8,
    /// Save plays to the account's YouTube history.
    pub history: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: Default::default(),
            content: Default::default(),
            discord: Default::default(),
            normalize: 2,
            skip: false,
            advance: true,
            endless: true,
            synced: true,
            offset: 0,
            eq: Default::default(),
            fade: 0,
            history: true,
        }
    }
}

pub fn eased(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl State {
    pub fn preferences(&mut self) {
        self.send(
            json!({"op":"preferences","skip":self.prefs.skip,"normalize":self.prefs.normalize,"eq":self.prefs.eq}),
        )
    }

    pub fn save(&mut self) {
        self.preferences();
        self.sync_presence(true);
        if !cfg!(any(test, feature = "testing"))
            && profiles::write(0, prefs_file(), &serde_json::to_vec(&self.prefs).unwrap()).is_err()
        {
            self.notice = t!("music-settings-not-saved").into()
        }
    }

    pub fn progress(&self) -> f32 {
        if let Some(f) = self.pulled {
            return f;
        }
        let target = if self.expanded { 1. } else { 0. };
        if self.duration() == 0. {
            return target;
        }
        self.transition.map_or(target, |(at, from)| {
            from + (target - from) * eased(at.elapsed().as_secs_f32() / self.duration())
        })
    }

    pub fn time_ms(&self) -> u64 {
        if let Some(f) = self.seeking {
            return (f * self.now().map_or(0, |t| t.len) as f32 * 1000.) as u64;
        }
        self.ms
            + if self.playback == Playback::Playing {
                self.anchor
                    .map_or(0, |a| a.elapsed().as_millis().min(160) as u64)
            } else {
                0
            }
    }

    pub fn seek(&mut self, ms: u64) {
        self.ms = ms;
        self.position = ms / 1000;
        self.anchor = None;
        self.send(json!({"op":"seek","at":ms}));
        self.sync_presence(true)
    }

    pub fn sign_in(&mut self) {
        if !self.login && !self.account {
            self.notice.clear();
            self.login = true;
            self.send(json!({"op":"login"}))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Category {
    #[default]
    Playback,
    Sound,
    Equalizer,
    Lyrics,
    Appearance,
    Content,
    Stats,
    Account,
    Discord,
}

impl Category {
    pub fn title(self) -> &'static str {
        match self {
            Self::Playback => t!("music-page-playback"),
            Self::Sound => t!("music-page-sound"),
            Self::Equalizer => t!("music-page-equalizer"),
            Self::Stats => t!("music-page-stats"),
            Self::Lyrics => t!("widgets-lyrics"),
            Self::Appearance => t!("common-appearance"),
            Self::Content => t!("music-page-content"),
            Self::Account => t!("music-page-account"),
            Self::Discord => "Discord",
        }
    }
}

#[cfg(test)]
mod tests;
