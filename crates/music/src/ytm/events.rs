//! What the player sends and gets.
use super::*;

impl State {
    pub fn hydrate(&mut self, v: &Value) {
        let Some(t) = self.queue.get_mut(self.index) else {
            return;
        };
        let old = t.len;
        let mut cover = None;
        let mut improved = false;
        if let Ok(extra) = serde_json::from_value::<Item>(v["metadata"].clone())
            && extra.id == t.id
        {
            if t.album_title.is_empty() {
                improved |= !extra.album_title.is_empty();
                t.album_title = extra.album_title;
            }
            if t.album_id.is_none() {
                t.album_id = extra.album_id;
            }
            if t.artist_id.is_none() {
                t.artist_id = extra.artist_id;
            }
            if t.len == 0 {
                t.len = extra.len
            }
            if t.main_artist.is_empty() && !extra.main_artist.is_empty() {
                t.main_artist = extra.main_artist;
                improved = true
            }
            if t.song.is_empty() && !extra.song.is_empty() {
                t.song = extra.song;
                improved = true
            }
            if t.artist.is_empty() {
                t.artist = extra.artist
            }
            if t.art.is_empty() && !extra.art.is_empty() {
                t.art = extra.art;
                cover = Some(t.art.clone())
            }
        }
        if let Some(length) = v["duration"].as_u64().filter(|n| *n > 0) {
            t.len = length
        }
        if old == t.len && !improved && cover.is_none() {
            return;
        }
        for item in self.rows.iter_mut().filter(|item| item.id == t.id) {
            item.len = t.len;
            item.art = t.art.clone();
            item.song = t.song.clone();
            item.main_artist = t.main_artist.clone();
            item.album_title = t.album_title.clone();
            item.artist_id = t.artist_id.clone();
            item.album_id = t.album_id.clone();
        }
        let retry = self.prefs.synced && self.timed.is_empty() && (old != t.len || improved);
        if let Some(url) = cover {
            self.send(json!({"op":"cover","g":self.g,"art":url}))
        }
        self.remember();
        self.sync_presence(true);
        if retry {
            self.lyrics = None;
            self.asking = false;
            self.unsung = Default::default();
            self.ask_lyrics()
        }
    }

    pub fn launch(&mut self) {
        self.open = true;
        self.start_again();
        if self.engine.is_some() && !self.home_loaded {
            self.home_loaded = true;
            if self.account {
                self.refresh_library()
            }
            self.show_home("")
        }
    }

    pub fn send(&mut self, v: Value) {
        if cfg!(any(test, feature = "testing")) {
            return;
        }
        if shows::on() {
            #[cfg(debug_assertions)]
            self.pretend(&v);
            return;
        }
        if self
            .engine
            .as_mut()
            .is_none_or(|e| writeln!(e.input, "{v}").is_err())
        {
            self.disconnected()
        }
    }

    pub fn disconnected(&mut self) {
        self.discord_link.clear();
        self.ducked = None;
        self.hushed = 0.;
        self.lined_up = None;
        self.spectrum_on = false;
        self.bands = [0.; 24];
        if self.engine.take().is_some() {
            if stayed(self.started) {
                self.launches = 0;
            }
            self.initialized = self.launches >= LAUNCHES
        }
        // What was asked gets no answer now.
        self.asking = false;
        self.similar = None;
        self.unlike = Default::default();
        self.last_presence = None;
        self.home_loaded = false;
        self.busy = false;
        self.login = false;
        self.account = false;
        self.fetching = false;
        self.switching = false;
        self.clear_navigation();
        self.picker = None;
        self.channels.clear();
        self.library_tab = LibraryTab::Playlists;
        self.ratings.clear();
        self.library_failed = false;
        self.saved.clear();
        self.liked_view = false;
        self.playback = Playback::Idle;
        self.notice = t!("music-stopped").into();
    }

    pub fn restore(&mut self, event: &Value) {
        // A startup reply must never displace a song the user just selected.
        if self.playback != Playback::Idle {
            return;
        }
        let Ok(queue) = serde_json::from_value::<Vec<Item>>(event["resume"].clone()) else {
            return;
        };
        let Some(index) = event["index"]
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
        else {
            return;
        };
        let Some(track) = queue.get(index) else {
            return;
        };
        if queue.iter().any(|t| t.list || t.id.is_empty()) {
            return;
        }
        let art = track.art.clone();
        let ms = event["ms"].as_u64().unwrap_or_default();
        self.ms = if track.len > 0 && ms >= track.len.saturating_mul(1000) {
            0
        } else {
            ms
        };
        self.position = self.ms / 1000;
        self.anchor = None;
        self.removed = None;
        self.queue = queue;
        self.source = event["source"].as_str().unwrap_or_default().into();
        self.index = index;
        self.shuffle = event["shuffle"] == true;
        self.repeat = serde_json::from_value(event["repeat"].clone()).unwrap_or_default();
        self.muted = event["muted"] == true;
        self.volume = event["volume"]
            .as_f64()
            .filter(|v| *v > 0. && *v <= 1.)
            .map(|v| v as f32);
        self.playback = Playback::Ready;
        self.cover = None;
        self.hue = None;
        self.send(json!({"op":"volume","value":self.level()}));
        if guard::music_was_on() && !std::mem::replace(&mut self.resumed, true) {
            self.play_at(self.index, self.ms)
        }
        if !art.is_empty() {
            self.send(json!({"op":"cover","g":self.g,"art":art}))
        }
        self.missing_metadata();
        self.request_rating(false);
    }

    pub fn receive(&mut self, v: Value) {
        if let Some(bands) = v["spectrum"].as_array() {
            if self.spectrum_on && v["g"].as_u64() == Some(self.g) {
                for (out, x) in self.bands.iter_mut().zip(bands) {
                    *out = *out * 0.55 + x.as_f64().unwrap_or_default().clamp(0., 1.) as f32 * 0.45
                }
            }
            return;
        }
        if v.is_null() {
            self.disconnected();
            return;
        }
        if v.get("resume").is_some() {
            self.restore(&v);
            return;
        }
        if let Some(link) = v["discord"].as_str() {
            self.discord_link = link.into();
            return;
        }
        if v.get("suggest").is_some() {
            self.suggested(&v);
            return;
        }
        if let Some(id) = v["rating"].as_str() {
            self.rating_response(id, &v);
            return;
        }
        if v.get("radio").is_some() {
            if !self.add_similar(&v) && !self.add_alike(&v) {
                self.start_radio(&v)
            }
            return;
        }
        if let Some(ok) = v["added"].as_bool() {
            self.added(ok);
            return;
        }
        if let Some(found) = v.get("metadata") {
            self.learn(found)
        }
        if self.account && v.get("channels").is_some() {
            self.channels = serde_json::from_value(v["channels"].clone()).unwrap_or_default();
            self.channel_epoch = v["channel_epoch"].as_u64().unwrap_or_default();
            return;
        }
        let switched = v["switched"].as_bool();
        if switched.is_some() {
            self.switching = false;
            if !self.account {
                return;
            }
            if switched == Some(false) {
                self.notice = t!("music-channel-not-switched").into();
                self.send(json!({"op":"channels"}));
                return;
            }
        }
        if let Some(ok) = v["account"].as_bool().or(switched) {
            let was = self.account;
            self.login = false;
            self.account = ok;
            self.confirm = false;
            if ok && !was {
                self.send(json!({"op":"channels"}));
                self.notice.clear();
                self.request_rating(false);
                if self.open {
                    if !local_audio() && self.heading == "Home" {
                        let keep = self.settings;
                        self.show_home("");
                        self.settings = keep;
                    }
                    self.refresh_library()
                }
            }
            if !ok || switched.is_some() {
                self.clear_navigation();
                self.picker = None;
                self.radio = None;
                self.channels.clear();
                self.switching = false;
                self.library_tab = LibraryTab::Playlists;
                self.library_failed = false;
                self.saved.clear();
                self.ratings.clear();
                self.liked_view = false;
                self.epoch += 1;
                self.fetching = false;
            }
            if (!ok || switched.is_some()) && was {
                self.expanded = false;
                self.thumbs.clear();
                self.cover = None;
                self.past = None;
                self.lyrics = None;
                self.timed.clear();
                self.ms = 0;
                self.anchor = None;
                self.queue.clear();
                self.removed = None;
                self.alike = Default::default();
                self.source.clear();
                self.collection = false;
                self.position = 0;
                self.g += 1;
                self.playback = Playback::Idle;
                self.send(json!({"op":"stop"}));
                self.request += 1;
                self.rows.clear();
                self.busy = false;
                self.heading = "Search".into();
                if switched.is_some() {
                    self.send(json!({"op":"channels"}));
                    self.library();
                    self.refresh_library();
                }
            } else if ok && self.heading == "Playlists" {
                self.browse("library", "", "Playlists")
            }
        }
        if v["epoch"].as_u64() == Some(self.epoch) && self.account {
            self.fetching = false;
            match serde_json::from_value(v["saved"].clone()) {
                Ok(items) => {
                    self.saved = items;
                    self.library_failed = false;
                }
                Err(_) => self.library_failed = true,
            }
            if self.in_library() && self.library_tab == LibraryTab::Playlists {
                self.busy = false;
                self.rows = self.saved.clone();
                self.notice = if self.library_failed {
                    t!("music-playlists-not-refreshed").into()
                } else {
                    String::new()
                };
            }
        }
        if let Some(n) = v["notice"].as_str().filter(|_| {
            v.get("request")
                .is_none_or(|id| id.as_u64() == Some(self.request))
        }) {
            self.notice = n.into();
            if v.get("request").is_none() {
                self.login = false;
            }
        }
        if v["for"].as_u64() == Some(self.request) {
            self.chips = serde_json::from_value(v["chips"].clone()).unwrap_or_default()
        }
        if v["page_for"].as_u64() == Some(self.request) {
            if self.liked_view && v.get("next").is_some() {
                self.more = v["next"].as_str().map(str::to_owned);
            }
            if let Ok(front) = serde_json::from_value(v["front"].clone()) {
                self.front = Some(front)
            }
            if let (Some(front), Some(cover)) = (&mut self.front, decode_art(&v, 256)) {
                front.cover = Some(cover)
            }
        }
        if v["request"].as_u64() == Some(self.request) {
            self.busy = false;
            let append = std::mem::take(&mut self.appending);
            if !append {
                self.thumbs.retain(|url, _| {
                    let alike = self.alike.rows.iter().flatten();
                    let mut kept = self.queue.iter().chain(&self.saved).chain(alike);
                    kept.any(|t| &t.art == url)
                });
                self.rows.clear();
            }
            match serde_json::from_value::<Vec<Item>>(v["rows"].clone()) {
                Ok(rows) => {
                    if self.liked_view {
                        for t in &rows {
                            let r = self.ratings.entry(t.rating_key().into()).or_default();
                            if !r.pending {
                                r.liked = true;
                                r.disliked = false;
                                r.version = 0;
                            }
                        }
                    }
                    self.rows.extend(rows)
                }
                Err(_) => self.notice = t!("music-not-loaded").into(),
            }
        }
        if let Some(link) = v["thumb"].as_str() {
            if self
                .rows
                .iter()
                .chain(&self.queue)
                .chain(&self.saved)
                .chain(self.alike.rows.iter().flatten())
                .any(|t| t.art == link)
                && let Some(pixels) = decode_art(&v, 128)
            {
                self.thumbs.insert(link.into(), pixels);
            }
            return;
        }
        if v["g"].as_u64() == Some(self.g) {
            if v.get("metadata").is_some() || v.get("duration").is_some() {
                self.hydrate(&v)
            }
            if let Some(text) = v["lyrics"].as_str()
                && v["token"].as_u64().unwrap_or(0) == self.lyric_token
            {
                self.asking = false;
                self.timed = serde_json::from_value(v["timed"].clone()).unwrap_or_default();
                self.timed.sort_by_key(|l| l.0);
                self.lyrics = Some(text.to_owned())
            }
            if v["unanswered"] == "lyrics" && v["token"].as_u64() == Some(self.lyric_token) {
                self.asking = false;
                if let Some(id) = self.now().map(|t| t.id.clone()) {
                    self.unsung.note(&id)
                }
            }
            if let Some(img) = decode_art(&v, 256) {
                let (color, bright) = art_color(&v).unzip();
                self.hue = color;
                self.bright = bright.unwrap_or(false);
                if self.cover.is_none() {
                    self.lit = Some(Instant::now());
                    if self
                        .now()
                        .is_some_and(|t| !self.thumbs.contains_key(&t.art))
                    {
                        self.dressed = self.lit
                    }
                }
                self.cover = Some(img)
            }
            if let Some(t) = v["ms"].as_u64() {
                self.ms = t;
                self.position = t / 1000;
                self.anchor = (v["playing"] == true).then(Instant::now);
                if v["playing"] == true {
                    self.count(t)
                }
            }
            match v["state"].as_str() {
                // A pause that is on its way counts more than what was said before it.
                Some("playing") if self.playback == Playback::Paused => {}
                Some("failed") if self.playback == Playback::Paused && v["again"] == true => {}
                Some("playing") => {
                    self.broken = 0;
                    let error = std::mem::take(&mut self.playback_error);
                    if self.notice == error {
                        self.notice.clear()
                    }
                    self.playback = Playback::Playing
                }
                Some("failed") => {
                    // The player tries again by itself, until somebody pauses it.
                    let now = if v["again"] == true {
                        Playback::Loading
                    } else {
                        Playback::Failed
                    };
                    let known = !self.playback_error.is_empty();
                    self.playback = now;
                    self.playback_error = v["reason"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .unwrap_or(t!("music-not-played"))
                        .into();
                    if !known {
                        let why = language::source(&self.playback_error);
                        let why = why.map_or_default(|why| format!(": {why}"));
                        margo_log::error("music", format!("A song does not play{why}"))
                    }
                    self.notice.clone_from(&self.playback_error);
                    if v["broken"] == true {
                        self.skip_broken()
                    }
                }
                Some("end") => {
                    self.playback = Playback::Idle;
                    self.position = 0;
                    self.ms = 0;
                    self.anchor = None;
                    if self.sleep == Some(sound::Sleep::AfterSong) {
                        self.sleep = None;
                        self.similar = None;
                        self.unlike = Default::default();
                        self.rating_note = Some((Instant::now(), t!("music-sleep-ended")))
                    } else if self.repeat == Repeat::One
                        && self.now().is_some_and(|t| !self.hidden(t))
                    {
                        self.play(self.index)
                    } else if self.prefs.advance || self.repeat == Repeat::All {
                        self.next_song()
                    }
                }
                _ => {}
            }
        }
    }
}
